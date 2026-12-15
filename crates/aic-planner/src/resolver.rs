//! 确定性优先级展开与两层不动点收敛求解器。
//!
//! 求解结构：
//! - 内层连续不动点：按统一工艺单元（原子配方 / 组合配方）收敛优先级分配、建筑上限截断回退、
//!   副产抵扣回收与控产余缺；
//! - 外层离散回灌：将活跃工艺展开为底层原子配方台数，按实际向上取整台数核算激活消耗与环境维持消耗。

use std::collections::{BTreeMap, BTreeSet};

use aic_data::{BuildingId, CATALOG, ItemId, RecipeId};

use crate::cycle;
use crate::environment::{self, AuxiliarySummary};
use crate::error::PlanError;
use crate::request::{EffectiveRules, PlanRequest, ProcessId};

const EPS: f64 = 1e-9;
const MAX_INNER_ITERS: usize = 600;
const MAX_OUTER_ITERS: usize = 32;
const DIVERGE_LIMIT: f64 = 1e12;
const RELAX_ALPHA: f64 = 0.5;

/// 某条工艺因触碰地区建筑上限而发生截断回退的记录。
#[derive(Debug, Clone)]
pub(crate) struct CapTruncation {
    /// 被截断的物品。
    pub item: ItemId,
    /// 被截断的工艺单元标识。
    pub process: ProcessId,
    /// 触顶的建筑。
    pub building: BuildingId,
    /// 建筑上限台数。
    pub limit: u32,
    /// 该工艺最终承接的产量速率（个/分钟）。
    pub fulfilled_rate: f64,
    /// 溢出至下一顺位工艺的剩余缺口速率（个/分钟）。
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
    /// 主生产分配：`(产出物品, 选用工艺) -> 理论运行倍率`。
    pub allocations: BTreeMap<(ItemId, ProcessId), f64>,
    /// 展开为底层原子配方后的总运行台数（含生产配方与环境维持配方）。
    pub recipe_machines: BTreeMap<RecipeId, f64>,
    /// 仅包含生产侧的底层原子配方总运行台数（用于激活消耗按比例分摊）。
    pub prod_recipe_machines: BTreeMap<RecipeId, f64>,
    /// 各物品被内部消耗抵扣掉的副产物量。
    pub byproduct_used: BTreeMap<ItemId, f64>,
    /// 各物品未被消纳的净副产物盈余量。
    pub byproduct_surplus: BTreeMap<ItemId, f64>,
    /// 各物品的外部直供量（用户在 `external_inputs` 中指定的物品）。
    pub external_supply: BTreeMap<ItemId, f64>,
    /// 无法通过允许工艺或副产满足的缺口。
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

    let item_order = build_item_order(&target_demands, &production_targets);

    let mut alloc: BTreeMap<(ItemId, ProcessId), f64> = BTreeMap::new();
    let mut extra_demands: BTreeMap<ItemId, f64> = BTreeMap::new();
    let mut auxiliary = AuxiliarySummary::default();
    let mut outer_converged = false;

    for _ in 0..MAX_OUTER_ITERS {
        converge_inner(
            &target_demands,
            &production_targets,
            &extra_demands,
            rules,
            &item_order,
            &mut alloc,
        )?;

        // 将全部活跃工艺（含组合配方）展开为底层原子配方台数，统一核算激活与环境消耗。
        let prod_recipe_machines = expand_to_atomic_recipe_machines(&alloc, rules);
        let next_aux = environment::compute_auxiliary_demands(&prod_recipe_machines, rules);

        if maps_close(&extra_demands, &next_aux.extra_demands, 1e-8) {
            auxiliary = next_aux;
            outer_converged = true;
            break;
        }
        extra_demands = next_aux.extra_demands.clone();
        auxiliary = next_aux;
    }

    if !outer_converged {
        return Err(PlanError::CycleNotConverged {
            cycle: "环境维持与激活消耗外层迭代在 32 轮内未收敛".to_string(),
        });
    }

    let snapshot = single_pass(
        &target_demands,
        &production_targets,
        &auxiliary.extra_demands,
        rules,
        &item_order,
        &alloc,
    );

    let prod_recipe_machines = expand_to_atomic_recipe_machines(&alloc, rules);
    let mut recipe_machines = prod_recipe_machines.clone();
    for (&rid, &m) in &auxiliary.maintenance_recipe_machines {
        *recipe_machines.entry(rid).or_insert(0.0) += m;
    }

    alloc.retain(|_, v| *v > EPS);
    recipe_machines.retain(|_, v| *v > EPS);

    Ok(SolvedFlows {
        target_demands,
        production_targets,
        controlled_surplus: snapshot.controlled_surplus,
        controlled_shortfalls: snapshot.controlled_shortfalls,
        allocations: alloc,
        recipe_machines,
        prod_recipe_machines,
        byproduct_used: snapshot.byproduct_used,
        byproduct_surplus: snapshot.byproduct_surplus,
        external_supply: snapshot.external_supply,
        unmet_demands: snapshot.unmet_demands,
        truncations: snapshot.truncations,
        auxiliary,
    })
}

struct PassSnapshot {
    next_alloc: BTreeMap<(ItemId, ProcessId), f64>,
    byproduct_used: BTreeMap<ItemId, f64>,
    byproduct_surplus: BTreeMap<ItemId, f64>,
    external_supply: BTreeMap<ItemId, f64>,
    unmet_demands: BTreeMap<ItemId, f64>,
    controlled_surplus: BTreeMap<ItemId, f64>,
    controlled_shortfalls: BTreeMap<ItemId, ControlledShortfall>,
    truncations: Vec<CapTruncation>,
}

/// 内层连续不动点迭代。
fn converge_inner(
    target_demands: &BTreeMap<ItemId, f64>,
    production_targets: &BTreeMap<ItemId, f64>,
    extra_demands: &BTreeMap<ItemId, f64>,
    rules: &EffectiveRules,
    item_order: &[ItemId],
    alloc: &mut BTreeMap<(ItemId, ProcessId), f64>,
) -> Result<(), PlanError> {
    let mut converged = false;
    for _ in 0..MAX_INNER_ITERS {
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
        let mut keys: BTreeSet<(ItemId, ProcessId)> = alloc.keys().cloned().collect();
        keys.extend(snap.next_alloc.keys().cloned());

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
            let cycle_desc = cycle::describe_active_cycle(alloc, rules)
                .unwrap_or_else(|| "存在发散的循环工艺依赖".to_string());
            return Err(PlanError::CycleNotConverged { cycle: cycle_desc });
        }

        if max_delta < 1e-9 {
            converged = true;
            break;
        }
    }

    if !converged {
        let cycle_desc = cycle::describe_active_cycle(alloc, rules)
            .unwrap_or_else(|| "多工艺耦合闭环在迭代上限内未能收敛".to_string());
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
    current_alloc: &BTreeMap<(ItemId, ProcessId), f64>,
) -> PassSnapshot {
    let (internal_demands, byproduct_supply) =
        collect_previous_round_flows(current_alloc, extra_demands, rules);
    let mut state = PassState::new(rules, byproduct_supply);
    for &item in item_order {
        state.allocate_item(item, target_demands, production_targets, &internal_demands);
    }
    state.finish()
}

/// 汇总上一轮活跃工艺产生的内部原料消耗与副产物供给池。
fn collect_previous_round_flows(
    current_alloc: &BTreeMap<(ItemId, ProcessId), f64>,
    extra_demands: &BTreeMap<ItemId, f64>,
    rules: &EffectiveRules,
) -> (BTreeMap<ItemId, f64>, BTreeMap<ItemId, f64>) {
    let mut internal_demands = extra_demands.clone();
    let mut byproduct_supply: BTreeMap<ItemId, f64> = BTreeMap::new();

    for ((primary_item, pid), &scale) in current_alloc {
        if scale <= EPS {
            continue;
        }
        let proc_def = rules.process(pid);
        for &(in_item, net_in) in &proc_def.net_inputs {
            if net_in > EPS {
                *internal_demands.entry(in_item).or_insert(0.0) += scale * net_in;
            }
        }
        for &(out_item, net_out) in &proc_def.net_outputs {
            if out_item == *primary_item {
                continue;
            }
            if net_out > EPS {
                *byproduct_supply.entry(out_item).or_insert(0.0) += scale * net_out;
            }
        }
    }
    (internal_demands, byproduct_supply)
}

/// 单次分配扫描期间的剩余建筑上限、副产物池与结果表。
struct PassState<'a> {
    rules: &'a EffectiveRules,
    remaining_building_cap: BTreeMap<BuildingId, f64>,
    remaining_byproduct: BTreeMap<ItemId, f64>,
    recycler_pool: BTreeMap<ItemId, f64>,
    next_alloc: BTreeMap<(ItemId, ProcessId), f64>,
    byproduct_used: BTreeMap<ItemId, f64>,
    external_supply: BTreeMap<ItemId, f64>,
    unmet_demands: BTreeMap<ItemId, f64>,
    controlled_surplus: BTreeMap<ItemId, f64>,
    controlled_shortfalls: BTreeMap<ItemId, ControlledShortfall>,
    truncations: Vec<CapTruncation>,
}

impl<'a> PassState<'a> {
    /// 以本轮生效的规则与副产物供给池初始化分配状态。
    fn new(rules: &'a EffectiveRules, byproduct_supply: BTreeMap<ItemId, f64>) -> Self {
        let remaining_building_cap = rules
            .building_limits
            .iter()
            .map(|(&building, &limit)| (building, f64::from(limit)))
            .collect();
        Self {
            rules,
            remaining_building_cap,
            remaining_byproduct: byproduct_supply.clone(),
            recycler_pool: byproduct_supply,
            next_alloc: BTreeMap::new(),
            byproduct_used: BTreeMap::new(),
            external_supply: BTreeMap::new(),
            unmet_demands: BTreeMap::new(),
            controlled_surplus: BTreeMap::new(),
            controlled_shortfalls: BTreeMap::new(),
            truncations: Vec::new(),
        }
    }

    /// 按确定性顺序展开单个物品需求：优先副产抵扣，再按工艺优先级链分配并处理上限截断。
    fn allocate_item(
        &mut self,
        item: ItemId,
        target_demands: &BTreeMap<ItemId, f64>,
        production_targets: &BTreeMap<ItemId, f64>,
        internal_demands: &BTreeMap<ItemId, f64>,
    ) {
        let rules = self.rules;
        let internal = *internal_demands.get(&item).unwrap_or(&0.0);
        let net_target = *target_demands.get(&item).unwrap_or(&0.0);
        let downstream = internal + net_target;

        let demand = match production_targets.get(&item).copied() {
            Some(controlled_rate) => {
                if downstream > controlled_rate + 1e-6 {
                    self.controlled_shortfalls.insert(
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
                        self.controlled_surplus.insert(item, surplus);
                    }
                }
                controlled_rate
            }
            None => downstream,
        };
        if demand <= EPS {
            return;
        }

        let mut remaining = demand;

        // 外部直供物品直接满足，不展开上游。
        if rules.external_inputs.contains(&item) {
            self.external_supply.insert(item, remaining);
            return;
        }

        // 优先用系统内自然产生的副产物抵扣需求。
        if let Some(avail) = self.remaining_byproduct.get_mut(&item)
            && *avail > EPS
        {
            let used = remaining.min(*avail);
            *avail -= used;
            remaining -= used;
            *self.byproduct_used.entry(item).or_insert(0.0) += used;
        }

        if remaining <= EPS {
            return;
        }

        // 副产专属物品无独立主生产工艺，副产池不足时直接记录缺口。
        if rules.byproduct_only_items.contains(&item) {
            self.unmet_demands.insert(item, remaining);
            return;
        }

        // 按显式优先级链依次分配候选工艺。
        for (cand_idx, pid) in rules.candidates(item).iter().enumerate() {
            if remaining <= EPS {
                break;
            }
            let proc_def = rules.process(pid);
            let net_out_per_unit = proc_def.net_output_of(item);
            if net_out_per_unit <= EPS {
                continue;
            }

            let ideal_scale = remaining / net_out_per_unit;
            let mut alloc_scale = ideal_scale;

            // 受副产物回收池限制的工艺，倍率不超过当前可用副产物池。
            let byproduct_limits = rules.byproduct_limiting_inputs(item, cand_idx, proc_def);
            for &(byp_item, net_in_per_unit) in &byproduct_limits {
                let avail = *self.recycler_pool.get(&byp_item).unwrap_or(&0.0);
                let max_s = (avail / net_in_per_unit).max(0.0);
                alloc_scale = alloc_scale.min(max_s);
            }

            // 受地区建筑数量上限约束的工艺（组合工艺按所有成员涉及的受限建筑同步截断）。
            let mut capped_building: Option<BuildingId> = None;
            for (&building, &weight) in &proc_def.building_weights {
                if weight <= EPS {
                    continue;
                }
                if let Some(&cap_left) = self.remaining_building_cap.get(&building) {
                    let max_s = (cap_left / weight).max(0.0);
                    if alloc_scale > max_s + EPS {
                        alloc_scale = max_s;
                        capped_building = Some(building);
                    }
                }
            }

            if alloc_scale > EPS {
                *self.next_alloc.entry((item, pid.clone())).or_insert(0.0) += alloc_scale;

                for (&building, &weight) in &proc_def.building_weights {
                    if let Some(cap_left) = self.remaining_building_cap.get_mut(&building) {
                        *cap_left = (*cap_left - alloc_scale * weight).max(0.0);
                    }
                }

                for &(byp_item, net_in_per_unit) in &byproduct_limits {
                    let consumed = alloc_scale * net_in_per_unit;
                    if let Some(avail) = self.recycler_pool.get_mut(&byp_item) {
                        *avail = (*avail - consumed).max(0.0);
                    }
                }

                let fulfilled = alloc_scale * net_out_per_unit;
                remaining = (remaining - fulfilled).max(0.0);

                if let Some(building) = capped_building {
                    self.truncations.push(CapTruncation {
                        item,
                        process: pid.clone(),
                        building,
                        limit: rules.building_limits[&building],
                        fulfilled_rate: fulfilled,
                        fallback_rate: remaining,
                    });
                }
            } else if let Some(building) = capped_building
                && !self
                    .truncations
                    .iter()
                    .any(|t| t.item == item && t.building == building)
            {
                self.truncations.push(CapTruncation {
                    item,
                    process: pid.clone(),
                    building,
                    limit: rules.building_limits[&building],
                    fulfilled_rate: 0.0,
                    fallback_rate: remaining,
                });
            }
        }

        if remaining > 1e-6 {
            self.unmet_demands.insert(item, remaining);
        }
    }

    /// 收束本轮结果并计算各物品未被消纳的净副产物盈余。
    fn finish(self) -> PassSnapshot {
        let mut byproduct_surplus = BTreeMap::new();
        for (&item, &left) in &self.remaining_byproduct {
            if left > 1e-6 {
                byproduct_surplus.insert(item, left);
            }
        }
        PassSnapshot {
            next_alloc: self.next_alloc,
            byproduct_used: self.byproduct_used,
            byproduct_surplus,
            external_supply: self.external_supply,
            unmet_demands: self.unmet_demands,
            controlled_surplus: self.controlled_surplus,
            controlled_shortfalls: self.controlled_shortfalls,
            truncations: self.truncations,
        }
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

/// 将活跃工艺单元（含组合配方）按成员比例展开为底层原子配方台数。
pub(crate) fn expand_to_atomic_recipe_machines(
    alloc: &BTreeMap<(ItemId, ProcessId), f64>,
    rules: &EffectiveRules,
) -> BTreeMap<RecipeId, f64> {
    let mut map = BTreeMap::new();
    for ((_, pid), &scale) in alloc {
        if scale <= EPS {
            continue;
        }
        for &(rid, ratio) in &rules.process(pid).members {
            let m = scale * ratio;
            if m > EPS {
                *map.entry(rid).or_insert(0.0) += m;
            }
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
