//! 产线规划结果与汇总报告模型（BOM、源头资源占比、净副产、电网功耗与诊断告警）。

use std::collections::BTreeMap;

use aic_data::{
    BELT_CAPACITY_PER_MIN, BuildingId, CATALOG, ItemCategory, ItemId, ItemMatter, RecipeId,
    RecipeKind, RegionId,
};
use serde::{Deserialize, Serialize};

use crate::environment::{EnvironmentAllocation, safe_ceil};
use crate::graph::{DependencyGraph, TreeNode};
use crate::request::{EffectiveRules, PlanTarget};
use crate::resolver::SolvedFlows;

const EPS: f64 = 1e-9;

/// 全局合并后的单条配方运行汇总。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecipeSummary {
    /// 配方标识。
    pub recipe: RecipeId,
    /// 配方中文名。
    pub recipe_name: String,
    /// 配方功能大类。
    pub kind: RecipeKind,
    /// 默认执行建筑标识。
    pub building: BuildingId,
    /// 建筑中文名。
    pub building_name: String,
    /// 精确理论台数。
    pub machines: f64,
    /// 向上取整实际台数。
    pub actual_machines: u32,
    /// 总净工艺输入列表（物品、每分钟速率）。
    pub inputs: Vec<(ItemId, f64)>,
    /// 总净产出列表（物品、每分钟速率）。
    pub outputs: Vec<(ItemId, f64)>,
    /// 该配方的主产物；仅用于区分主产与副产展示。
    pub primary_output: Option<ItemId>,
    /// 固定激活消耗列表（物品、每分钟速率）。
    pub activation_inputs: Vec<(ItemId, f64)>,
}

/// 建筑设备清单（BOM）单行。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuildingBomEntry {
    /// 建筑标识。
    pub building: BuildingId,
    /// 建筑中文名。
    pub building_name: String,
    /// 精确理论台数合计。
    pub exact_count: f64,
    /// 按各配方分别向上取整后的总建造台数（同一种建筑跑不同配方无法混跑，故按配方向上取整后求和）。
    pub actual_count: u32,
    /// 单台额定耗电功率。
    pub power_per_unit: u32,
    /// 该类建筑总耗电功率（按 `actual_count` 计）。
    pub total_power_usage: u32,
    /// 地区全区建造数量上限（若无上限则为 `None`）。
    pub region_limit: Option<u32>,
    /// 是否触发或达到上限。
    pub at_or_over_limit: bool,
}

/// 单个物品在明晦阵列上的直穿过带明细。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FormationItemLane {
    /// 过阵原料物品标识。
    pub input_item: ItemId,
    /// 过阵原料中文名。
    pub input_name: String,
    /// 转化产出物品标识。
    pub output_item: ItemId,
    /// 转化产出中文名。
    pub output_name: String,
    /// 净产出速率（个/分钟）。
    pub net_output_per_min: f64,
    /// 含自返料在内的过阵传送带总流量（个/分钟）。
    pub gross_belt_rate_per_min: f64,
    /// 理论连续过阵带数（按传送带满载速率折算）。
    pub continuous_belts: f64,
    /// 该物品不混带所需的整带条数。
    pub discrete_belts: u32,
}

/// 明晦阵列直穿过带与投影理论下限单类汇总。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FormationLaneSummary {
    /// 阵列类型标识。
    pub building: BuildingId,
    /// 阵列中文名。
    pub building_name: String,
    /// 该阵列上按物品拆分的过带明细。
    pub items: Vec<FormationItemLane>,
    /// 净产出速率合计（个/分钟）。
    pub net_output_per_min: f64,
    /// 含自返料在内的过阵传送带总流量合计（个/分钟）。
    pub gross_belt_rate_per_min: f64,
    /// 理论连续过阵带数合计（按传送带满载速率折算）。
    pub continuous_belts: f64,
    /// 按单物品不混带分别向上取整后的整带条数合计。
    pub discrete_belts: u32,
    /// 按单片 `5×5` 直穿最多 5 条满带折算的理论最少片数。
    pub min_zones: u32,
    /// 该类阵列所需的总投影片数。
    pub projections: u32,
}

/// 源头自然资源消耗与地区上限占比。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResourceUsage {
    /// 自然资源物品标识。
    pub item: ItemId,
    /// 中文名。
    pub item_name: String,
    /// 物品形态（固态 / 液态 / 气态）。
    pub matter: ItemMatter,
    /// 每分钟总消耗速率。
    pub rate_per_min: f64,
    /// 地区供应上限（无上限如无限清水/沉积酸时为 `None`）。
    pub region_limit: Option<f64>,
    /// 占地区上限的百分比（`0.0..`）。
    pub utilization_pct: Option<f64>,
    /// 是否超过地区供应上限。
    pub exceeded: bool,
}

/// 单个物品在当前规划产线中的角色分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemFlowRole {
    /// 用户指定的最终目标产物。
    Target,
    /// 用户显式控制总产速的中间或共享产物。
    Controlled,
    /// 产线流转中的中间产物。
    Intermediate,
    /// 源头自然资源（矿石、清水、沉积酸、气体与农作物）。
    Resource,
    /// 未被完全消纳的净副产盈余物品。
    Byproduct,
}

/// 单个物品（最终产物、中间产物、源头资源或副产）的稳态速率汇总。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemFlowSummary {
    /// 物品强类型标识。
    pub item: ItemId,
    /// 中文名。
    pub item_name: String,
    /// 物品形态（固态 / 液态 / 气态）。
    pub matter: ItemMatter,
    /// 在本产线中的角色分类。
    pub role: ItemFlowRole,
    /// 稳态总产出速率（个/分钟，含主产、副产及外部直供；不含自返料重复计数）。
    pub production_per_min: f64,
    /// 稳态内部总消耗速率（个/分钟，含下游工艺净消耗、固定激活消耗与环境维持消耗）。
    pub internal_consumption_per_min: f64,
    /// 稳态净产出速率（个/分钟，`总产出 - 内部消耗`；目标产物等于净目标，纯中间产物为 `0`）。
    pub net_output_per_min: f64,
    /// 同配方自返料回流速率（个/分钟）。
    pub self_return_per_min: f64,
    /// 按稳态总流量（含自返料）折算的传送带（30/min）或管道（120/min）条数。
    pub logistics_lines: f64,
}

/// 净副产物盈余项。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ByproductSurplus {
    /// 物品标识。
    pub item: ItemId,
    /// 中文名。
    pub item_name: String,
    /// 形态。
    pub matter: ItemMatter,
    /// 未被内部消纳的每分钟净盈余速率。
    pub rate_per_min: f64,
}

/// 电网功率汇总。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PowerSummary {
    /// 全部规划设备（按各配方向上取整台数）总耗电功率。
    pub total_power_usage: u32,
    /// 协议核心基础自带发电量（固定 `200`）。
    pub protocol_core_base_output: u32,
    /// 仍需通过热能池等外部发电补足的净电力缺口。
    pub net_power_required: u32,
}

/// 规划告警级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WarningLevel {
    /// 提示性说明。
    Info,
    /// 需要注意的工程风险。
    Warn,
}

/// 单条规划诊断告警。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanWarning {
    /// 告警级别。
    pub level: WarningLevel,
    /// 告警中文描述。
    pub message: String,
}

/// 完整静态产线规划结果（可序列化为 JSON）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanResult {
    /// 目标地区标识。
    pub region: RegionId,
    /// 地区中文名。
    pub region_name: String,
    /// 合并后的目标产物列表。
    pub targets: Vec<PlanTarget>,
    /// 用户显式控制稳态总产速的中间或共享产物列表。
    pub production_targets: Vec<PlanTarget>,
    /// 面向展示的统一多树根节点列表（含目标树、环境维持树与独立抽取的共享中间产物树）。
    pub tree_roots: Vec<TreeNode>,
    /// 完整轻量依赖图（节点、流量边、Kahn 拓扑分层）。
    pub graph: DependencyGraph,
    /// 全局合并后的活跃配方运行列表。
    pub recipes: Vec<RecipeSummary>,
    /// 全部活跃物品（最终产物、中间产物、源头资源、副产）的稳态速率汇总。
    pub items: Vec<ItemFlowSummary>,
    /// 真实建造设备清单。
    pub bom: Vec<BuildingBomEntry>,
    /// 明晦阵列直穿过带与投影理论下限汇总。
    pub formation_lanes: Vec<FormationLaneSummary>,
    /// 源头自然资源消耗与地区上限占比。
    pub resources: Vec<ResourceUsage>,
    /// 未被内部消纳的净副产物盈余清单。
    pub byproducts: Vec<ByproductSurplus>,
    /// 环境发射设备汇总。
    pub environment: Vec<EnvironmentAllocation>,
    /// 电网耗电汇总。
    pub power: PowerSummary,
    /// 诊断告警与关键路径说明。
    pub warnings: Vec<PlanWarning>,
}

/// 将稳态求解结果、依赖图与树视图组装为完整的 `PlanResult`。
pub(crate) fn build_report(
    solved: &SolvedFlows,
    rules: &EffectiveRules,
    graph: DependencyGraph,
    tree_roots: Vec<TreeNode>,
) -> PlanResult {
    let region_def = CATALOG.region(rules.region);

    let targets: Vec<PlanTarget> = solved
        .target_demands
        .iter()
        .map(|(&item, &rate_per_min)| PlanTarget { item, rate_per_min })
        .collect();
    let production_targets: Vec<PlanTarget> = solved
        .production_targets
        .iter()
        .map(|(&item, &rate_per_min)| PlanTarget { item, rate_per_min })
        .collect();

    // 1. 汇总全局配方列表。
    let mut recipes = Vec::new();
    for (&rid, &machines) in &solved.recipe_machines {
        if machines <= EPS {
            continue;
        }
        let r = CATALOG.recipe(rid);
        let b = if r.kind.is_environment_maintenance() {
            solved
                .auxiliary
                .environment_allocations
                .iter()
                .find(|allocation| allocation.maintenance_recipe == rid)
                .map_or_else(|| r.default_building(), |allocation| allocation.emitter)
        } else {
            r.default_building()
        };
        let actual_machines = safe_ceil(machines);

        let inputs: Vec<(ItemId, f64)> = r
            .inputs
            .iter()
            .filter_map(|i| {
                let net = r.input_rate_per_min(i.item) - r.output_rate_per_min(i.item);
                (net > EPS).then_some((i.item, machines * net))
            })
            .collect();
        let outputs: Vec<(ItemId, f64)> = r
            .outputs
            .iter()
            .filter_map(|o| {
                let net = r.output_rate_per_min(o.item) - r.input_rate_per_min(o.item);
                (net > EPS).then_some((o.item, machines * net))
            })
            .collect();
        let activation_inputs = solved
            .auxiliary
            .activation_by_recipe
            .get(&rid)
            .cloned()
            .unwrap_or_default();

        recipes.push(RecipeSummary {
            recipe: rid,
            recipe_name: r.name.to_string(),
            kind: r.kind,
            building: b,
            building_name: CATALOG.building(b).name.to_string(),
            machines,
            actual_machines,
            inputs,
            outputs,
            primary_output: r.primary_output(),
            activation_inputs,
        });
    }

    // 1.5. 核算全部活跃物品（最终产物、中间产物、源头资源、副产）的稳态产出/消耗/净产速率。
    let mut item_prod: BTreeMap<ItemId, f64> = BTreeMap::new();
    let mut item_cons: BTreeMap<ItemId, f64> = BTreeMap::new();
    let mut item_self_return: BTreeMap<ItemId, f64> = BTreeMap::new();

    for (&rid, &machines) in &solved.recipe_machines {
        if machines <= EPS {
            continue;
        }
        let r = CATALOG.recipe(rid);
        for input in r.inputs {
            let gross_in = r.input_rate_per_min(input.item);
            let same_out = r.output_rate_per_min(input.item);
            if gross_in > same_out + EPS {
                *item_cons.entry(input.item).or_insert(0.0) += machines * (gross_in - same_out);
                if same_out > EPS {
                    *item_self_return.entry(input.item).or_insert(0.0) += machines * same_out;
                }
            }
        }
        for output in r.outputs {
            let gross_out = r.output_rate_per_min(output.item);
            let same_in = r.input_rate_per_min(output.item);
            if gross_out > same_in + EPS {
                *item_prod.entry(output.item).or_insert(0.0) += machines * (gross_out - same_in);
            }
        }
        if let Some(acts) = solved.auxiliary.activation_by_recipe.get(&rid) {
            for &(act_item, act_rate) in acts {
                if act_rate > EPS {
                    *item_cons.entry(act_item).or_insert(0.0) += act_rate;
                }
            }
        }
    }
    for (&item, &rate) in &solved.external_supply {
        if rate > EPS {
            *item_prod.entry(item).or_insert(0.0) += rate;
        }
    }

    let mut items = Vec::new();
    for &item in ItemId::ALL {
        let prod = *item_prod.get(&item).unwrap_or(&0.0);
        let cons = *item_cons.get(&item).unwrap_or(&0.0);
        let self_ret = *item_self_return.get(&item).unwrap_or(&0.0);
        if prod <= EPS && cons <= EPS {
            continue;
        }
        let raw_net = prod - cons;
        let net_output_per_min = if raw_net.abs() < 1e-6 { 0.0 } else { raw_net };
        let item_def = CATALOG.item(item);
        let role = if solved.target_demands.contains_key(&item) {
            ItemFlowRole::Target
        } else if solved.production_targets.contains_key(&item) {
            ItemFlowRole::Controlled
        } else if item_def.category == ItemCategory::NaturalResource {
            ItemFlowRole::Resource
        } else if net_output_per_min > 1e-4 {
            ItemFlowRole::Byproduct
        } else {
            ItemFlowRole::Intermediate
        };
        let throughput = prod.max(cons) + self_ret;
        let line_cap = item_def.matter().channel_capacity_per_min();
        items.push(ItemFlowSummary {
            item,
            item_name: item_def.name.to_string(),
            matter: item_def.matter(),
            role,
            production_per_min: prod,
            internal_consumption_per_min: cons,
            net_output_per_min,
            self_return_per_min: self_ret,
            logistics_lines: throughput / line_cap,
        });
    }
    // 按角色分组（最终产物 → 中间产物 → 源头资源 → 副产盈余），同组保持 ItemId 任务引入顺序。
    items.sort_by_key(|entry| (entry.role, entry.item));

    // 2. 分别汇总真实建造设备清单与明晦阵列直穿过带（阵列为传送带区域，不计入实体设备台数）。
    let mut bom_map: BTreeMap<BuildingId, (f64, u32)> = BTreeMap::new();
    let mut formation_map: BTreeMap<BuildingId, (Vec<FormationItemLane>, u32)> = BTreeMap::new();
    for rs in &recipes {
        if rs.kind.is_formation() {
            let r = CATALOG.recipe(rs.recipe);
            let input_item = r.inputs.first().map(|i| i.item).unwrap_or(ItemId::Xiranite);
            let output_item = r.primary_output().unwrap_or(input_item);
            let net_out: f64 = rs.outputs.iter().map(|(_, rate)| *rate).sum();
            let gross_rate = rs.machines * r.input_rate_per_min(input_item);
            let continuous_belts = gross_rate / BELT_CAPACITY_PER_MIN;
            let discrete_belts = safe_ceil(continuous_belts);
            let layers = r.environment.map_or(1, |e| u32::from(e.units));

            let entry = formation_map
                .entry(rs.building)
                .or_insert_with(|| (Vec::new(), 0));
            entry.0.push(FormationItemLane {
                input_item,
                input_name: CATALOG.item(input_item).name.to_string(),
                output_item,
                output_name: CATALOG.item(output_item).name.to_string(),
                net_output_per_min: net_out,
                gross_belt_rate_per_min: gross_rate,
                continuous_belts,
                discrete_belts,
            });
            entry.1 = entry.1.max(layers);
        } else {
            let entry = bom_map.entry(rs.building).or_insert((0.0, 0));
            entry.0 += rs.machines;
            entry.1 += rs.actual_machines;
        }
    }

    let mut formation_lanes = Vec::new();
    for (building, (mut lane_items, layers)) in formation_map {
        lane_items.sort_by_key(|it| (it.input_item, it.output_item));
        let net_output_per_min: f64 = lane_items.iter().map(|it| it.net_output_per_min).sum();
        let gross_belt_rate_per_min: f64 =
            lane_items.iter().map(|it| it.gross_belt_rate_per_min).sum();
        let continuous_belts = gross_belt_rate_per_min / BELT_CAPACITY_PER_MIN;
        let discrete_belts: u32 = lane_items.iter().map(|it| it.discrete_belts).sum();
        let min_zones = discrete_belts.div_ceil(5);
        formation_lanes.push(FormationLaneSummary {
            building,
            building_name: CATALOG.building(building).name.to_string(),
            items: lane_items,
            net_output_per_min,
            gross_belt_rate_per_min,
            continuous_belts,
            discrete_belts,
            min_zones,
            projections: min_zones * layers,
        });
    }

    let mut bom = Vec::new();
    let mut total_power_usage = 0u32;
    for (building, (exact_count, actual_count)) in bom_map {
        let b_def = CATALOG.building(building);
        let power_total = actual_count.saturating_mul(b_def.power_demand());
        total_power_usage = total_power_usage.saturating_add(power_total);
        let region_limit = rules.building_limits.get(&building).copied();
        let at_or_over_limit = region_limit.is_some_and(|lim| actual_count >= lim);
        bom.push(BuildingBomEntry {
            building,
            building_name: b_def.name.to_string(),
            exact_count,
            actual_count,
            power_per_unit: b_def.power_demand(),
            total_power_usage: power_total,
            region_limit,
            at_or_over_limit,
        });
    }

    // 3. 汇总源头自然资源消耗（取采集配方产出 + 外部直供的自然资源）与地区上限占比。
    let mut resource_rates: BTreeMap<ItemId, f64> = BTreeMap::new();
    for rs in &recipes {
        if rs.kind == RecipeKind::Extraction {
            for &(item, rate) in &rs.outputs {
                *resource_rates.entry(item).or_insert(0.0) += rate;
            }
        }
    }
    for (&item, &rate) in &solved.external_supply {
        if CATALOG.item(item).category == ItemCategory::NaturalResource {
            *resource_rates.entry(item).or_insert(0.0) += rate;
        }
    }

    let mut resources = Vec::new();
    for (item, rate_per_min) in resource_rates {
        if rate_per_min <= EPS {
            continue;
        }
        let item_def = CATALOG.item(item);
        let region_limit = rules.resource_limits.get(&item).copied();
        let (utilization_pct, exceeded) = match region_limit {
            Some(lim) if lim > EPS => (
                Some((rate_per_min / lim) * 100.0),
                rate_per_min > lim + 1e-6,
            ),
            Some(_) => (None, rate_per_min > 1e-6),
            None => (None, false),
        };
        resources.push(ResourceUsage {
            item,
            item_name: item_def.name.to_string(),
            matter: item_def.matter(),
            rate_per_min,
            region_limit,
            utilization_pct,
            exceeded,
        });
    }

    // 4. 汇总未被消纳的净副产物盈余。
    let byproducts: Vec<ByproductSurplus> = solved
        .byproduct_surplus
        .iter()
        .map(|(&item, &rate_per_min)| {
            let item_def = CATALOG.item(item);
            ByproductSurplus {
                item,
                item_name: item_def.name.to_string(),
                matter: item_def.matter(),
                rate_per_min,
            }
        })
        .collect();

    // 5. 汇总电网功耗（协议核心基础供电 200）。
    let protocol_core_base_output = CATALOG
        .building(BuildingId::ProtocolCore)
        .base_power_output();
    let power = PowerSummary {
        total_power_usage,
        protocol_core_base_output,
        net_power_required: total_power_usage.saturating_sub(protocol_core_base_output),
    };

    // 6. 生成清晰的中文诊断告警。
    let mut warnings = Vec::new();
    for t in &solved.truncations {
        warnings.push(PlanWarning {
            level: WarningLevel::Info,
            message: format!(
                "「{}」触碰地区上限（{} ≤ {} 台）：「{}」承接 {:.2}/min，剩余 {:.2}/min 已自动回退至下一顺位配方",
                CATALOG.item(t.item).name,
                CATALOG.building(t.building).name,
                t.limit,
                rules.process(&t.process).name,
                t.fulfilled_rate,
                t.fallback_rate
            ),
        });
    }
    for sf in &solved.auxiliary.environment_shortfalls {
        warnings.push(PlanWarning {
            level: WarningLevel::Warn,
            message: format!(
                "环境设备「{}」（{}）需 {} 台，受地区上限 {} 台限制仅分配 {} 台，环境覆盖存在 {} 台缺口",
                CATALOG.building(sf.emitter).name,
                sf.label,
                sf.required_count,
                sf.limit,
                sf.allocated_count,
                sf.required_count.saturating_sub(sf.allocated_count)
            ),
        });
    }
    for res in &resources {
        if res.exceeded {
            let lim = res.region_limit.unwrap_or(0.0);
            warnings.push(PlanWarning {
                level: WarningLevel::Warn,
                message: format!(
                    "源头资源「{}」需求 {:.2}/min 超过地区「{}」上限 {:.2}/min",
                    res.item_name, res.rate_per_min, region_def.name, lim
                ),
            });
        }
    }
    for (&item, sf) in &solved.controlled_shortfalls {
        warnings.push(PlanWarning {
            level: WarningLevel::Warn,
            message: format!(
                "控产物品「{}」设定总产速 {:.2}/min 低于下游总需求 {:.2}/min，存在 {:.2}/min 供给缺口",
                CATALOG.item(item).name,
                sf.controlled_rate,
                sf.downstream_demand,
                sf.shortfall
            ),
        });
    }
    for (&item, &deficit) in &solved.unmet_demands {
        warnings.push(PlanWarning {
            level: WarningLevel::Warn,
            message: format!(
                "物品「{}」存在 {:.2}/min 供给缺口（当前副产物或地区允许配方不足以覆盖）",
                CATALOG.item(item).name,
                deficit
            ),
        });
    }
    for byp in &byproducts {
        warnings.push(PlanWarning {
            level: WarningLevel::Warn,
            message: format!(
                "存在未被内部消纳的副产物盈余：「{}」{:.2}/min（实机需接入废料处理机、净水节点或防堵机制）",
                byp.item_name, byp.rate_per_min
            ),
        });
    }

    PlanResult {
        region: rules.region,
        region_name: region_def.name.to_string(),
        targets,
        production_targets,
        tree_roots,
        graph,
        recipes,
        items,
        bom,
        formation_lanes,
        resources,
        byproducts,
        environment: solved.auxiliary.environment_allocations.clone(),
        power,
        warnings,
    }
}
