//! 产线规划结果与汇总报告模型（BOM、源头资源占比、净副产、电网功耗与诊断告警）。

use std::collections::BTreeMap;

use aic_data::{
    BuildingId, CATALOG, ItemCategory, ItemId, ItemMatter, RecipeId, RecipeKind, RegionId,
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
    /// 提示性说明（例如触发了正常的上限截断回退）。
    Info,
    /// 需要注意的工程风险（例如副产盈余需处理、源头资源超配额、缺少副产污水）。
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

/// 完整静态产线规划结果（可序列化为 JSON 供后续 `aic sim --compare` 理论对照）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanResult {
    /// 目标地区标识。
    pub region: RegionId,
    /// 地区中文名。
    pub region_name: String,
    /// 合并后的目标产物列表。
    pub targets: Vec<PlanTarget>,
    /// 面向展示的依赖树根节点列表（含环境维持子树）。
    pub tree_roots: Vec<TreeNode>,
    /// 完整轻量依赖图（节点、流量边、Kahn 拓扑分层）。
    pub graph: DependencyGraph,
    /// 全局合并后的活跃配方运行列表。
    pub recipes: Vec<RecipeSummary>,
    /// 建筑设备清单（BOM）。
    pub bom: Vec<BuildingBomEntry>,
    /// 源头自然资源消耗与地区上限占比。
    pub resources: Vec<ResourceUsage>,
    /// 未被内部消纳的净副产物盈余清单。
    pub byproducts: Vec<ByproductSurplus>,
    /// 环境发射设备（气体散布机、分影明晦炉）汇总。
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

    // 1. 汇总全局配方列表。
    let mut recipes = Vec::new();
    for (&rid, &machines) in &solved.recipe_machines {
        if machines <= EPS {
            continue;
        }
        let r = CATALOG.recipe(rid);
        let b = r.default_building();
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
            activation_inputs,
        });
    }

    // 2. 按建筑类型汇总 BOM（同一建筑跑不同配方时，各自向上取整再求和）。
    let mut bom_map: BTreeMap<BuildingId, (f64, u32)> = BTreeMap::new();
    for rs in &recipes {
        let entry = bom_map.entry(rs.building).or_insert((0.0, 0));
        entry.0 += rs.machines;
        entry.1 += rs.actual_machines;
    }

    let mut bom = Vec::new();
    let mut total_power_usage = 0u32;
    for (building, (exact_count, actual_count)) in bom_map {
        let b_def = CATALOG.building(building);
        let power_total = actual_count.saturating_mul(b_def.power_usage);
        total_power_usage = total_power_usage.saturating_add(power_total);
        let region_limit = rules.building_limits.get(&building).copied();
        let at_or_over_limit = region_limit.is_some_and(|lim| actual_count >= lim);
        bom.push(BuildingBomEntry {
            building,
            building_name: b_def.name.to_string(),
            exact_count,
            actual_count,
            power_per_unit: b_def.power_usage,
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
            Some(lim) if lim > EPS => (Some((rate_per_min / lim) * 100.0), rate_per_min > lim + 1e-6),
            Some(_) => (None, rate_per_min > 1e-6),
            None => (None, false),
        };
        resources.push(ResourceUsage {
            item,
            item_name: item_def.name.to_string(),
            matter: item_def.matter,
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
                matter: item_def.matter,
                rate_per_min,
            }
        })
        .collect();

    // 5. 汇总电网功耗（协议核心基础供电 200）。
    let protocol_core_base_output = CATALOG.building(BuildingId::ProtocolCore).power_output;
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
                CATALOG.recipe(t.recipe).name,
                t.fulfilled_rate,
                t.fallback_rate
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
        tree_roots,
        graph,
        recipes,
        bom,
        resources,
        byproducts,
        environment: solved.auxiliary.environment_allocations.clone(),
        power,
        warnings,
    }
}
