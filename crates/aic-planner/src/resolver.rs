//! 确定性优先级展开与两层不动点收敛求解器。
//!
//! 求解结构：
//! - 内层连续不动点：同步收敛优先级分配、建筑上限截断回退、自返料折算、副产抵扣/回收与正增益循环；
//! - 外层离散回灌：按实际向上取整台数核算激活消耗与环境维持消耗，回灌至内层直至稳态。

use std::collections::{BTreeMap, BTreeSet};

use aic_data::{BuildingId, CATALOG, ItemId, RecipeId};

use crate::cycle;
use crate::environment::{self, AuxiliarySummary};
use crate::error::PlanError;
use crate::request::{EffectiveRules, PlanRequest};

const EPS: f64 = 1e-9;
const MAX_INNER_ITERS: usize = 600;
const MAX_OUTER_ITERS: usize = 32;
const DIVERGE_LIMIT: f64 = 1e12;
const RELAX_ALPHA: f64 = 0.5;

/// 某条配方因触碰地区建筑上限而发生截断回退的记录。
#[derive(Debug, Clone)]
pub(crate) struct CapTruncation {
    /// 被截断的物品。
    pub item: ItemId,
    /// 被截断的配方。
    pub recipe: RecipeId,
    /// 触顶的建筑。
    pub building: BuildingId,
    /// 建筑上限台数。
    pub limit: u32,
    /// 该配方最终承接的产量速率（个/分钟）。
    pub fulfilled_rate: f64,
    /// 溢出至下一顺位配方的剩余缺口速率（个/分钟）。
    pub fallback_rate: f64,
}

/// 控产物料设定的稳态总产速低于下游实际总需求时的缺口记录。
#[derive(Debug, Clone)]
pub(crate) struct ControlledShortfall {
    /// 用户设定的稳态总产速。
    pub controlled_rate: f64,
    /// 下游实际总需求速率（含内部消耗与净目标）。
    pub downstream_demand: f64,
    /// 缺口速率（`downstream_demand - controlled_rate`）。
    pub shortfall: f64,
}

/// 完整收敛后的内部流量解。
#[derive(Debug, Clone)]
pub(crate) struct SolvedFlows {
    /// 目标净需求汇总（同一物品多个目标会自动合并）。
    pub target_demands: BTreeMap<ItemId, f64>,
    /// 用户设定的中间或共享产物稳态总产速控制项。
    pub production_targets: BTreeMap<ItemId, f64>,
    /// 控产物料覆盖下游内部消耗后的净余产出量。
    pub controlled_surplus: BTreeMap<ItemId, f64>,
    /// 控产物料总产速低于下游需求时的缺口明细。
    pub controlled_shortfalls: BTreeMap<ItemId, ControlledShortfall>,
    /// 主生产分配：`(产出物品, 选用配方) -> 理论运行台数`。
    pub allocations: BTreeMap<(ItemId, RecipeId), f64>,
    /// 按配方汇总的总运行台数（含生产配方与环境维持配方）。
    pub recipe_machines: BTreeMap<RecipeId, f64>,
    /// 各物品被内部消耗抵扣掉的副产物量。
    pub byproduct_used: BTreeMap<ItemId, f64>,
    /// 各物品未被消纳的净副产物盈余量。
    pub byproduct_surplus: BTreeMap<ItemId, f64>,
    /// 各物品的外部直供量（用户在 `external_inputs` 中指定的物品）。
    pub external_supply: BTreeMap<ItemId, f64>,
    /// 无法通过允许配方或副产满足的缺口。
    pub unmet_demands: BTreeMap<ItemId, f64>,
    /// 建筑上限截断回退记录。
    pub truncations: Vec<CapTruncation>,
    /// 附加机制（激活消耗与环境发射设备）核算明细。
    pub auxiliary: AuxiliarySummary,
}

/// 执行两层不动点规划求解。
pub(crate) fn solve(
    request: &PlanRequest,
    rules: &EffectiveRules,
) -> Result<SolvedFlows, PlanError> {
    // 汇总目标净需求与控产总产速，并预先校验相关物品在当前地区至少存在可用来源。
    let mut target_demands: BTreeMap<ItemId, f64> = BTreeMap::new();
    for target in &request.targets {
        *target_demands.entry(target.item).or_insert(0.0) += target.rate_per_min;
    }
    let production_targets = request.production_targets.clone();
    for &item in target_demands.keys().chain(production_targets.keys()) {
        if !rules.external_inputs.contains(&item)
            && !rules.byproduct_only_items.contains(&item)
            && rules.candidates(item).is_empty()
        {
            return Err(PlanError::NoAvailableRecipe {
                region: CATALOG.region(rules.region).name,
                item: CATALOG.item(item).name,
            });
        }
    }

    // 确定物品分配优先级顺序：用户目标与控产物品优先，其余按枚举序保证确定性。
    let item_order = build_item_order(&target_demands, &production_targets);

    let mut alloc: BTreeMap<(ItemId, RecipeId), f64> = BTreeMap::new();
    let mut extra_demands: BTreeMap<ItemId, f64> = BTreeMap::new();
    let mut auxiliary = AuxiliarySummary::default();

    for _outer in 0..MAX_OUTER_ITERS {
        // 1. 内层连续不动点迭代收敛。
        converge_inner(
            &target_demands,
            &production_targets,
            &extra_demands,
            rules,
            &item_order,
            &mut alloc,
        )?;

        // 2. 基于收敛后的生产配方台数，核算固定激活消耗与环境发射设备需求。
        let prod_recipe_machines = aggregate_recipe_machines(&alloc);
        let next_aux = environment::compute_auxiliary_demands(&prod_recipe_machines);

        // 3. 检查外层附加需求是否已完全稳定。
        if maps_close(&extra_demands, &next_aux.extra_demands, 1e-8) {
            auxiliary = next_aux;
            break;
        }
        extra_demands = next_aux.extra_demands.clone();
        auxiliary = next_aux;
    }

    // 4. 在最终稳态下执行一次精确单步快照，提取截断记录、副产抵扣、控产余缺与缺口诊断。
    let snapshot = single_pass(
        &target_demands,
        &production_targets,
        &auxiliary.extra_demands,
        rules,
        &item_order,
        &alloc,
    );

    // 合并生产配方与环境维持配方的总运行台数。
    let mut recipe_machines = aggregate_recipe_machines(&alloc);
    for (&rid, &m) in &auxiliary.maintenance_recipe_machines {
        *recipe_machines.entry(rid).or_insert(0.0) += m;
    }

    // 清理接近零的噪声项。
    alloc.retain(|_, v| *v > EPS);
    recipe_machines.retain(|_, v| *v > EPS);

    Ok(SolvedFlows {
        target_demands,
        production_targets,
        controlled_surplus: snapshot.controlled_surplus,
        controlled_shortfalls: snapshot.controlled_shortfalls,
        allocations: alloc,
        recipe_machines,
        byproduct_used: snapshot.byproduct_used,
        byproduct_surplus: snapshot.byproduct_surplus,
        external_supply: snapshot.external_supply,
        unmet_demands: snapshot.unmet_demands,
        truncations: snapshot.truncations,
        auxiliary,
    })
}

struct PassSnapshot {
    next_alloc: BTreeMap<(ItemId, RecipeId), f64>,
    byproduct_used: BTreeMap<ItemId, f64>,
    byproduct_surplus: BTreeMap<ItemId, f64>,
    external_supply: BTreeMap<ItemId, f64>,
    unmet_demands: BTreeMap<ItemId, f64>,
    controlled_surplus: BTreeMap<ItemId, f64>,
    controlled_shortfalls: BTreeMap<ItemId, ControlledShortfall>,
    truncations: Vec<CapTruncation>,
}

/// 内层连续不动点迭代（松弛阻尼兼顾正增益种植环与负反馈副产回收环）。
fn converge_inner(
    target_demands: &BTreeMap<ItemId, f64>,
    production_targets: &BTreeMap<ItemId, f64>,
    extra_demands: &BTreeMap<ItemId, f64>,
    rules: &EffectiveRules,
    item_order: &[ItemId],
    alloc: &mut BTreeMap<(ItemId, RecipeId), f64>,
) -> Result<(), PlanError> {
    let mut converged = false;
    for _iter in 0..MAX_INNER_ITERS {
        let snap = single_pass(
            target_demands,
            production_targets,
            extra_demands,
            rules,
            item_order,
            alloc,
        );

        let mut max_delta = 0.0_f64;
        let mut max_val = 0.0_f64;
        let mut keys: BTreeSet<(ItemId, RecipeId)> = alloc.keys().copied().collect();
        keys.extend(snap.next_alloc.keys().copied());

        for key in keys {
            let old_v = *alloc.get(&key).unwrap_or(&0.0);
            let new_v = *snap.next_alloc.get(&key).unwrap_or(&0.0);
            let blended = old_v + RELAX_ALPHA * (new_v - old_v);
            max_delta = max_delta.max((new_v - old_v).abs());
            max_val = max_val.max(blended.abs());
            if blended > EPS {
                alloc.insert(key, blended);
            } else {
                alloc.remove(&key);
            }
        }

        if max_val > DIVERGE_LIMIT || !max_val.is_finite() {
            let cycle_desc = cycle::describe_active_cycle(alloc)
                .unwrap_or_else(|| "存在发散的循环配方依赖".to_string());
            return Err(PlanError::CycleNotConverged { cycle: cycle_desc });
        }

        if max_delta < 1e-9 {
            converged = true;
            break;
        }
    }

    if !converged {
        let cycle_desc = cycle::describe_active_cycle(alloc)
            .unwrap_or_else(|| "多配方耦合闭环在迭代上限内未能收敛".to_string());
        return Err(PlanError::CycleNotConverged { cycle: cycle_desc });
    }

    Ok(())
}

/// 执行单次确定性优先级分配扫描。
fn single_pass(
    target_demands: &BTreeMap<ItemId, f64>,
    production_targets: &BTreeMap<ItemId, f64>,
    extra_demands: &BTreeMap<ItemId, f64>,
    rules: &EffectiveRules,
    item_order: &[ItemId],
    current_alloc: &BTreeMap<(ItemId, RecipeId), f64>,
) -> PassSnapshot {
    // 1. 计算各物品的内部消耗（附加激活/环境需求 + 上一轮活跃配方的净工艺原料消耗）与下游总需求。
    let mut internal_demands: BTreeMap<ItemId, f64> = BTreeMap::new();
    for (&item, &rate) in extra_demands {
        *internal_demands.entry(item).or_insert(0.0) += rate;
    }

    // 2. 计算副产物供给池：仅统计“为主产物 Y != X 分配的配方所附带产出的净物品 X”。
    let mut byproduct_supply: BTreeMap<ItemId, f64> = BTreeMap::new();

    for (&(primary_item, rid), &machines) in current_alloc {
        if machines <= EPS {
            continue;
        }
        let recipe = CATALOG.recipe(rid);

        // 净原料消耗（扣除同一配方内的自返料输出）。
        for input in recipe.inputs {
            let net_in =
                recipe.input_rate_per_min(input.item) - recipe.output_rate_per_min(input.item);
            if net_in > EPS {
                *internal_demands.entry(input.item).or_insert(0.0) += machines * net_in;
            }
        }

        // 附带副产物供给。
        for output in recipe.outputs {
            if output.item == primary_item {
                continue;
            }
            let net_out =
                recipe.output_rate_per_min(output.item) - recipe.input_rate_per_min(output.item);
            if net_out > EPS {
                *byproduct_supply.entry(output.item).or_insert(0.0) += machines * net_out;
            }
        }
    }

    // 3. 按确定性顺序分配各物品需求：优先抵扣副产物 → 再按配方优先级链展开并处理建筑上限截断。
    let mut remaining_building_cap: BTreeMap<BuildingId, f64> = rules
        .building_limits
        .iter()
        .map(|(&b, &lim)| (b, f64::from(lim)))
        .collect();
    let mut remaining_byproduct = byproduct_supply.clone();
    // 独立的副产回收额度池：与副产物抵扣解耦，避免同一次扫描内因物品枚举顺序导致重复扣减。
    let mut recycler_pool = byproduct_supply.clone();
    let mut next_alloc: BTreeMap<(ItemId, RecipeId), f64> = BTreeMap::new();
    let mut byproduct_used: BTreeMap<ItemId, f64> = BTreeMap::new();
    let mut external_supply: BTreeMap<ItemId, f64> = BTreeMap::new();
    let mut unmet_demands: BTreeMap<ItemId, f64> = BTreeMap::new();
    let mut controlled_surplus: BTreeMap<ItemId, f64> = BTreeMap::new();
    let mut controlled_shortfalls: BTreeMap<ItemId, ControlledShortfall> = BTreeMap::new();
    let mut truncations = Vec::new();

    for &item in item_order {
        let internal = *internal_demands.get(&item).unwrap_or(&0.0);
        let net_target = *target_demands.get(&item).unwrap_or(&0.0);
        let downstream = internal + net_target;

        // 若该物品存在稳态总产速控制，则按设定总产速锁定上游供给，并核算余量或缺口。
        let demand = match production_targets.get(&item).copied() {
            Some(controlled_rate) => {
                if downstream > controlled_rate + 1e-6 {
                    controlled_shortfalls.insert(
                        item,
                        ControlledShortfall {
                            controlled_rate,
                            downstream_demand: downstream,
                            shortfall: downstream - controlled_rate,
                        },
                    );
                } else {
                    let surplus = controlled_rate - internal;
                    if surplus > 1e-6 {
                        controlled_surplus.insert(item, surplus);
                    }
                }
                controlled_rate
            }
            None => downstream,
        };
        if demand <= EPS {
            continue;
        }

        let mut remaining = demand;

        // 3a. 若用户将该物品标记为外部直供，则直接由外部供给满足，不展开上游。
        if rules.external_inputs.contains(&item) {
            external_supply.insert(item, remaining);
            continue;
        }

        // 3b. 优先用系统内自然产生的副产物抵扣需求。
        if let Some(avail) = remaining_byproduct.get_mut(&item)
            && *avail > EPS
        {
            let used = remaining.min(*avail);
            *avail -= used;
            remaining -= used;
            *byproduct_used.entry(item).or_insert(0.0) += used;
        }

        if remaining <= EPS {
            continue;
        }

        // 3c. 副产专属物品（无独立主生产配方）若副产池不足，直接记录缺口而不强行造废料。
        if rules.byproduct_only_items.contains(&item) {
            unmet_demands.insert(item, remaining);
            continue;
        }

        // 3d. 按显式优先级链依次分配候选配方。
        for (cand_idx, &rid) in rules.candidates(item).iter().enumerate() {
            if remaining <= EPS {
                break;
            }
            let recipe = CATALOG.recipe(rid);
            let net_out_per_machine =
                recipe.output_rate_per_min(item) - recipe.input_rate_per_min(item);
            if net_out_per_machine <= EPS {
                continue;
            }

            let ideal_machines = remaining / net_out_per_machine;
            let mut alloc_machines = ideal_machines;

            // 受副产物回收池限制的配方，运行台数不超过当前可用副产物池。
            let byproduct_limits = rules.byproduct_limiting_inputs(item, cand_idx, recipe);
            for &(byp_item, net_in_per_machine) in &byproduct_limits {
                let avail = *recycler_pool.get(&byp_item).unwrap_or(&0.0);
                let max_m = (avail / net_in_per_machine).max(0.0);
                alloc_machines = alloc_machines.min(max_m);
            }

            // 受地区建筑数量上限约束的配方。
            let building = recipe.default_building();
            let mut hit_building_cap = false;
            if let Some(&cap_left) = remaining_building_cap.get(&building)
                && alloc_machines > cap_left + EPS
            {
                alloc_machines = cap_left.max(0.0);
                hit_building_cap = true;
            }

            if alloc_machines > EPS {
                *next_alloc.entry((item, rid)).or_insert(0.0) += alloc_machines;

                // 扣减建筑剩余配额。
                if let Some(cap_left) = remaining_building_cap.get_mut(&building) {
                    *cap_left = (*cap_left - alloc_machines).max(0.0);
                }

                // 扣减回收额度池，防止多个回收配方超额瓜分同一份副产物。
                for &(byp_item, net_in_per_machine) in &byproduct_limits {
                    let consumed = alloc_machines * net_in_per_machine;
                    if let Some(avail) = recycler_pool.get_mut(&byp_item) {
                        *avail = (*avail - consumed).max(0.0);
                    }
                }

                let fulfilled = alloc_machines * net_out_per_machine;
                remaining = (remaining - fulfilled).max(0.0);

                if hit_building_cap {
                    truncations.push(CapTruncation {
                        item,
                        recipe: rid,
                        building,
                        limit: rules.building_limits[&building],
                        fulfilled_rate: fulfilled,
                        fallback_rate: remaining,
                    });
                }
            } else if hit_building_cap
                && !truncations
                    .iter()
                    .any(|t| t.item == item && t.building == building)
            {
                truncations.push(CapTruncation {
                    item,
                    recipe: rid,
                    building,
                    limit: rules.building_limits[&building],
                    fulfilled_rate: 0.0,
                    fallback_rate: remaining,
                });
            }
        }

        if remaining > 1e-6 {
            unmet_demands.insert(item, remaining);
        }
    }

    // 4. 计算各物品最终未被消纳的净副产物盈余。
    let mut byproduct_surplus = BTreeMap::new();
    for (&item, &left) in &remaining_byproduct {
        if left > 1e-6 {
            byproduct_surplus.insert(item, left);
        }
    }

    PassSnapshot {
        next_alloc,
        byproduct_used,
        byproduct_surplus,
        external_supply,
        unmet_demands,
        controlled_surplus,
        controlled_shortfalls,
        truncations,
    }
}

/// 构造确定性物品处理顺序（用户目标与控产物品优先，其余按 `ItemId::ALL` 顺序）。
fn build_item_order(
    target_demands: &BTreeMap<ItemId, f64>,
    production_targets: &BTreeMap<ItemId, f64>,
) -> Vec<ItemId> {
    let mut order = Vec::with_capacity(ItemId::COUNT);
    let mut seen = BTreeSet::new();
    for &item in target_demands.keys().chain(production_targets.keys()) {
        if seen.insert(item) {
            order.push(item);
        }
    }
    for &item in ItemId::ALL {
        if seen.insert(item) {
            order.push(item);
        }
    }
    order
}

fn aggregate_recipe_machines(
    alloc: &BTreeMap<(ItemId, RecipeId), f64>,
) -> BTreeMap<RecipeId, f64> {
    let mut map = BTreeMap::new();
    for (&(_, rid), &machines) in alloc {
        if machines > EPS {
            *map.entry(rid).or_insert(0.0) += machines;
        }
    }
    map
}

fn maps_close(a: &BTreeMap<ItemId, f64>, b: &BTreeMap<ItemId, f64>, tol: f64) -> bool {
    let mut keys: BTreeSet<ItemId> = a.keys().copied().collect();
    keys.extend(b.keys().copied());
    keys.into_iter().all(|k| {
        let va = *a.get(&k).unwrap_or(&0.0);
        let vb = *b.get(&k).unwrap_or(&0.0);
        (va - vb).abs() <= tol
    })
}
