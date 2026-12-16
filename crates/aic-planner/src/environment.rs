//! 终末地特有附加机制核算器：固定激活消耗与区域覆盖环境设备。
//!
//! 统一基于 `aic-data` 的通用元数据（`RecipeDef::activation_inputs`、
//! `RecipeDef::environment`、`BuildingDef::ranges` 与 `BuildingRole::EnvironmentEmitter`）进行核算，
//! 不针对特定配方写死特判。

use std::collections::BTreeMap;

use aic_data::{
    BuildingId, CATALOG, EnvironmentEmitterDef, EnvironmentKind, ItemId, RecipeDef, RecipeId,
    environment_domain,
};
use serde::{Deserialize, Serialize};

use crate::request::EffectiveRules;

/// 浮点取整容差，防止 `1.000000000001` 误向上取整为 `2`。
pub(crate) const CEIL_EPS: f64 = 1e-9;

/// 安全的向上取整台数计算。
pub(crate) fn safe_ceil(value: f64) -> u32 {
    if value <= CEIL_EPS {
        0
    } else {
        (value - CEIL_EPS).ceil().max(0.0) as u32
    }
}

/// 单类环境发射设备的规划分配明细。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnvironmentAllocation {
    /// 环境发射设备标识。
    pub emitter: BuildingId,
    /// 环境发射设备中文名称。
    pub emitter_name: String,
    /// 提供的环境域类别（或聚合说明）。
    pub label: String,
    /// 该环境设备执行的周期性维持配方标识。
    pub maintenance_recipe: RecipeId,
    /// 维持配方中文名称。
    pub maintenance_recipe_name: String,
    /// 所需发射设备整数台数。
    pub emitter_count: u32,
    /// 维持消耗明细（物品、总每分钟速率）。
    pub maintenance_inputs: Vec<(ItemId, f64)>,
}

/// 环境发射设备受地区建造上限截断后产生的台数缺口记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EnvironmentShortfall {
    /// 受限的环境发射设备标识。
    pub emitter: BuildingId,
    /// 环境域类别或投影说明。
    pub label: String,
    /// 满足工艺需求理论所需发射设备台数。
    pub required_count: u32,
    /// 在地区上限内实际分配到的台数。
    pub allocated_count: u32,
    /// 地区允许该设备的建造上限。
    pub limit: u32,
}

/// 附加机制核算总结果（激活消耗 + 环境发射设备维持消耗）。
#[derive(Debug, Clone, Default)]
pub(crate) struct AuxiliarySummary {
    /// 按配方记录的固定激活消耗明细（走 `ActivationInput` 独立通道）。
    pub activation_by_recipe: BTreeMap<RecipeId, Vec<(ItemId, f64)>>,
    /// 所有环境发射设备的分配列表。
    pub environment_allocations: Vec<EnvironmentAllocation>,
    /// 环境发射设备受地区建造上限截断后的缺口列表。
    pub environment_shortfalls: Vec<EnvironmentShortfall>,
    /// 环境维持配方对应的整数运行台数（用于并入 BOM、依赖图与树视图）。
    pub maintenance_recipe_machines: BTreeMap<RecipeId, f64>,
    /// 需要回灌到上游需求链的全部附加原料需求（激活消耗 + 环境维持消耗）。
    pub extra_demands: BTreeMap<ItemId, f64>,
}

/// 根据当前各生产配方的运行台数，核算固定激活消耗与环境发射设备需求（遵循禁用配方与建筑上限）。
pub(crate) fn compute_auxiliary_demands(
    recipe_machines: &BTreeMap<RecipeId, f64>,
    rules: &EffectiveRules,
) -> AuxiliarySummary {
    let mut summary = AuxiliarySummary::default();

    // 1. 核算每条带 `activation_inputs` 的配方的固定激活消耗（按向上取整台数、每台一路最低维持计）。
    for (&rid, &machines) in recipe_machines {
        if machines <= CEIL_EPS {
            continue;
        }
        let recipe = CATALOG.recipe(rid);
        if recipe.activation_inputs.is_empty() {
            continue;
        }
        let actual_machines = safe_ceil(machines) as f64;
        let mut items = Vec::with_capacity(recipe.activation_inputs.len());
        for act in recipe.activation_inputs {
            let rate = actual_machines * act.per_min;
            items.push((act.item, rate));
            *summary.extra_demands.entry(act.item).or_insert(0.0) += rate;
        }
        summary.activation_by_recipe.insert(rid, items);
    }

    // 2. 汇总各环境发射设备在不同环境域下的需求单位数：
    //    - 常规制造设备：按 `ceil(台数) * req.units` 累加；
    //    - 阵列原地转化（`RecipeKind::Formation`）：不同物品不混带直穿，先按单配方换算整带数，
    //      再按单片 `5×5` 最多并行 5 条满带折算片数并乘以叠层数。
    let mut machine_env_units: BTreeMap<(BuildingId, EnvironmentKind), u32> = BTreeMap::new();
    let mut formation_belts: BTreeMap<(BuildingId, EnvironmentKind), (u32, u32)> = BTreeMap::new();

    for (&rid, &machines) in recipe_machines {
        if machines <= CEIL_EPS {
            continue;
        }
        let recipe = CATALOG.recipe(rid);
        let Some(env) = recipe.environment else {
            continue;
        };
        let Some(emitter) = rules.environment_emitter(env.kind) else {
            continue;
        };
        if recipe.kind.is_formation() {
            let entry = formation_belts.entry((emitter, env.kind)).or_insert((0, 0));
            // 直穿一片 5×5 区域长度 5 格 = 1 条传送带。
            entry.0 += safe_ceil(machines / 5.0);
            entry.1 = entry.1.max(u32::from(env.units));
        } else {
            let units = safe_ceil(machines) * u32::from(env.units);
            *machine_env_units.entry((emitter, env.kind)).or_insert(0) += units;
        }
    }

    // 将阵列总整带数按单片 5×5 极限并行带宽（投影区宽度）折算为环境投影片数。
    for ((emitter, kind), (belts, max_layers)) in formation_belts {
        let building = CATALOG.building(emitter);
        let lanes_per_zone = building
            .ranges
            .iter()
            .find(|r| matches!(r.effect, aic_data::RangeEffect::LuminanceProjection { .. }))
            .map(|r| u32::from(r.rect.width))
            .unwrap_or(5)
            .max(1);
        let zones = belts.div_ceil(lanes_per_zone);
        let units = zones * max_layers;
        *machine_env_units.entry((emitter, kind)).or_insert(0) += units;
    }

    // 按发射设备聚合，分别处理单类气体散布类与双侧投影配对类（明/晦/双侧）。
    let mut by_emitter: BTreeMap<BuildingId, Vec<(EnvironmentKind, u32)>> = BTreeMap::new();
    for ((emitter, kind), units) in machine_env_units {
        if units > 0 {
            by_emitter.entry(emitter).or_default().push((kind, units));
        }
    }

    for (emitter, reqs) in by_emitter {
        // 检查是否包含明/晦/双侧投影（双侧发射设备可一炉同时覆盖 1 侧明 + 1 侧晦）。
        let mut light_sides = 0u32;
        let mut dark_sides = 0u32;
        let mut dual_units = 0u32;
        let mut gas_reqs = Vec::new();

        for (kind, units) in reqs {
            match kind {
                EnvironmentKind::LightProjection => light_sides += units,
                EnvironmentKind::DarkProjection => dark_sides += units,
                EnvironmentKind::DualProjection => dual_units += units,
                EnvironmentKind::InertGas
                | EnvironmentKind::AcidGas
                | EnvironmentKind::WaterVapor
                | EnvironmentKind::Xiragen => {
                    gas_reqs.push((kind, units));
                }
            }
        }

        let emitter_limit = rules.building_limits.get(&emitter).copied();
        let mut remaining_emitter_cap = emitter_limit;

        // 气体散布类按气种独立配置设备台数（不同气种不能由同一台散布机同时散布）。
        for (kind, units) in gas_reqs {
            let Some(emitter_def) = environment_domain(kind).emitter(emitter) else {
                continue;
            };
            let capacity = u32::from(emitter_def.capacity).max(1);
            let required = units.div_ceil(capacity);
            let mut count = required;
            if let Some(rem) = remaining_emitter_cap.as_mut() {
                count = count.min(*rem);
                *rem = rem.saturating_sub(count);
            }
            if count < required
                && let Some(limit) = emitter_limit
            {
                summary.environment_shortfalls.push(EnvironmentShortfall {
                    emitter,
                    label: env_kind_label(kind).to_string(),
                    required_count: required,
                    allocated_count: count,
                    limit,
                });
            }
            if let Some(maint_recipe) = maintenance_recipe_for(emitter, emitter_def, kind, rules) {
                push_env_allocation(
                    &mut summary,
                    emitter,
                    env_kind_label(kind).to_string(),
                    maint_recipe,
                    count,
                );
            }
        }

        // 投影类：每座双侧炉投射 2 片且两侧可任选明/晦，总台数为 ceil((明片 + 晦片) / 2)。
        let total_light = light_sides + dual_units.div_ceil(2);
        let total_dark = dark_sides + dual_units.div_ceil(2);
        let total_projections = total_light + total_dark;
        if total_projections > 0 {
            let Some(emitter_def) =
                environment_domain(EnvironmentKind::DualProjection).emitter(emitter)
            else {
                continue;
            };
            let capacity = u32::from(emitter_def.capacity).max(1);
            let required = total_projections.div_ceil(capacity);
            let mut count = required;
            if let Some(rem) = remaining_emitter_cap.as_mut() {
                count = count.min(*rem);
                *rem = rem.saturating_sub(count);
            }
            let label = format!("明{total_light}/晦{total_dark}");
            if count < required
                && let Some(limit) = emitter_limit
            {
                summary.environment_shortfalls.push(EnvironmentShortfall {
                    emitter,
                    label: label.clone(),
                    required_count: required,
                    allocated_count: count,
                    limit,
                });
            }
            if let Some(maint_recipe) =
                maintenance_recipe_for(emitter, emitter_def, EnvironmentKind::DualProjection, rules)
            {
                push_env_allocation(&mut summary, emitter, label, maint_recipe, count);
            }
        }
    }

    summary
}

/// 从环境域能力表登记的顺序中，选择当前规则允许且发射类别匹配的维持配方。
fn maintenance_recipe_for(
    emitter: BuildingId,
    emitter_def: &EnvironmentEmitterDef,
    kind: EnvironmentKind,
    rules: &EffectiveRules,
) -> Option<RecipeId> {
    emitter_def
        .maintenance_recipes
        .iter()
        .copied()
        .find(|&recipe_id| {
            let recipe = CATALOG.recipe(recipe_id);
            rules.allowed_atomic.contains(&recipe_id)
                && recipe.buildings.contains(&emitter)
                && recipe
                    .kind
                    .emitted_environment()
                    .is_some_and(|emission| emission.satisfies(kind))
        })
}

/// 将环境设备分配结果写入汇总并回灌其维持原料需求。
fn push_env_allocation(
    summary: &mut AuxiliarySummary,
    emitter: BuildingId,
    label: String,
    maintenance_recipe: RecipeId,
    emitter_count: u32,
) {
    if emitter_count == 0 {
        return;
    }
    let building = CATALOG.building(emitter);
    let recipe: &RecipeDef = CATALOG.recipe(maintenance_recipe);
    let mut maintenance_inputs = Vec::with_capacity(recipe.inputs.len());
    for input in recipe.inputs {
        let rate = f64::from(emitter_count) * recipe.input_rate_per_min(input.item);
        maintenance_inputs.push((input.item, rate));
        *summary.extra_demands.entry(input.item).or_insert(0.0) += rate;
    }
    *summary
        .maintenance_recipe_machines
        .entry(maintenance_recipe)
        .or_insert(0.0) += f64::from(emitter_count);
    summary.environment_allocations.push(EnvironmentAllocation {
        emitter,
        emitter_name: building.name.to_string(),
        label,
        maintenance_recipe,
        maintenance_recipe_name: recipe.name.to_string(),
        emitter_count,
        maintenance_inputs,
    });
}

/// 返回环境域类别对应的中文简短标签。
fn env_kind_label(kind: EnvironmentKind) -> &'static str {
    match kind {
        EnvironmentKind::InertGas => "惰气",
        EnvironmentKind::AcidGas => "酸气",
        EnvironmentKind::WaterVapor => "水蒸气",
        EnvironmentKind::Xiragen => "息壤气",
        EnvironmentKind::LightProjection => "明投影",
        EnvironmentKind::DarkProjection => "晦投影",
        EnvironmentKind::DualProjection => "明/晦投影",
    }
}
