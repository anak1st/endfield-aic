//! 终末地特有附加机制核算器：固定激活消耗与区域覆盖环境设备。
//!
//! 统一基于 `aic-data` 的通用元数据（`RecipeDef::activation_inputs`、
//! `RecipeDef::environment`、`BuildingDef::coverage`）进行核算，不针对特定配方写死特判。

use std::collections::BTreeMap;

use aic_data::{
    BuildingId, CATALOG, EnvironmentKind, ItemId, RecipeDef, RecipeId, RecipeKind,
};
use serde::{Deserialize, Serialize};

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
    /// 环境发射设备标识（如气体散布机、分影明晦炉）。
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

/// 附加机制核算总结果（激活消耗 + 环境发射设备维持消耗）。
#[derive(Debug, Clone, Default)]
pub(crate) struct AuxiliarySummary {
    /// 按配方记录的固定激活消耗明细（走 `ActivationInput` 独立通道）。
    pub activation_by_recipe: BTreeMap<RecipeId, Vec<(ItemId, f64)>>,
    /// 所有环境发射设备的分配列表。
    pub environment_allocations: Vec<EnvironmentAllocation>,
    /// 环境维持配方对应的整数运行台数（用于并入 BOM、依赖图与树视图）。
    pub maintenance_recipe_machines: BTreeMap<RecipeId, f64>,
    /// 需要回灌到上游需求链的全部附加原料需求（激活消耗 + 环境维持消耗）。
    pub extra_demands: BTreeMap<ItemId, f64>,
}

/// 根据当前各生产配方的运行台数，核算固定激活消耗与环境发射设备需求。
pub(crate) fn compute_auxiliary_demands(
    recipe_machines: &BTreeMap<RecipeId, f64>,
) -> AuxiliarySummary {
    let mut summary = AuxiliarySummary::default();

    // 1. 核算每条带 `activation_inputs` 的配方的固定激活消耗（按向上取整台数计）。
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

    // 2. 汇总各环境发射设备在不同环境域下的需求单位数。
    //    - 常规制造设备（如天有洪炉、提纯机、气体反应炉）：按 `ceil(台数) * req.units` 累加单位数；
    //    - 阵列原地转化（`RecipeKind::Formation`）：1×1 格阵列位于发射设备 `reach_x × reach_y` 投影区内，
    //      按 `ceil(总格数 / 投影区格数)` 换算重叠投影区数，再乘该环境所需阶数（`req.units`）。
    let mut machine_env_units: BTreeMap<(BuildingId, EnvironmentKind), u32> = BTreeMap::new();
    let mut formation_tiles: BTreeMap<(BuildingId, EnvironmentKind), (f64, u32)> = BTreeMap::new();

    for (&rid, &machines) in recipe_machines {
        if machines <= CEIL_EPS {
            continue;
        }
        let recipe = CATALOG.recipe(rid);
        let Some(env) = recipe.environment else {
            continue;
        };
        if recipe.kind == RecipeKind::Formation {
            let entry = formation_tiles
                .entry((env.emitter, env.kind))
                .or_insert((0.0, 0));
            entry.0 += machines;
            entry.1 = entry.1.max(u32::from(env.units));
        } else {
            let units = safe_ceil(machines) * u32::from(env.units);
            *machine_env_units.entry((env.emitter, env.kind)).or_insert(0) += units;
        }
    }

    // 将阵列投影区数折算为环境单位数，并入 `machine_env_units`。
    for ((emitter, kind), (tiles, max_layers)) in formation_tiles {
        let building = CATALOG.building(emitter);
        let zone_area = building
            .coverage
            .map(|c| f64::from(c.reach_x) * f64::from(c.reach_y))
            .unwrap_or(25.0)
            .max(1.0);
        let zones = safe_ceil(tiles / zone_area);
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
        let building = CATALOG.building(emitter);
        let Some(cov) = building.coverage else {
            continue;
        };
        let capacity = u32::from(cov.planning_capacity).max(1);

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
                EnvironmentKind::InertGas | EnvironmentKind::AcidGas => {
                    gas_reqs.push((kind, units));
                }
            }
        }

        // 气体散布类按气种独立配置设备台数（惰气与酸气不能由同一台散布机同时散布）。
        for (kind, units) in gas_reqs {
            let count = units.div_ceil(capacity);
            let maint_recipe = maintenance_recipe_for(emitter, kind, cov.maintenance_recipe);
            push_env_allocation(
                &mut summary,
                emitter,
                env_kind_label(kind).to_string(),
                maint_recipe,
                count,
            );
        }

        // 投影类配对计算：每座双侧炉提供 1 明 + 1 晦，总台数取 max(总明侧数, 总晦侧数)。
        let total_light = light_sides + dual_units.div_ceil(2);
        let total_dark = dark_sides + dual_units.div_ceil(2);
        if total_light > 0 || total_dark > 0 {
            let count = if capacity >= 2 {
                total_light.max(total_dark)
            } else {
                total_light + total_dark
            };
            let label = format!("明/晦投影（明 {total_light} 侧 / 晦 {total_dark} 侧）");
            push_env_allocation(&mut summary, emitter, label, cov.maintenance_recipe, count);
        }
    }

    summary
}

/// 根据发射设备与环境类别选择对应的维持配方。
fn maintenance_recipe_for(
    emitter: BuildingId,
    kind: EnvironmentKind,
    default_recipe: RecipeId,
) -> RecipeId {
    let preferred_item = match kind {
        EnvironmentKind::InertGas => Some(ItemId::Inergen),
        EnvironmentKind::AcidGas => Some(ItemId::Acridgen),
        _ => None,
    };
    if let Some(target_gas) = preferred_item
        && let Some(found) = CATALOG.recipes().find(|r| {
            r.kind == RecipeKind::EnvironmentMaintenance
                && r.buildings.contains(&emitter)
                && r.inputs.iter().any(|i| i.item == target_gas)
        })
    {
        return found.id;
    }
    default_recipe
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

fn env_kind_label(kind: EnvironmentKind) -> &'static str {
    match kind {
        EnvironmentKind::InertGas => "惰气环境",
        EnvironmentKind::AcidGas => "酸气环境",
        EnvironmentKind::LightProjection => "明投影",
        EnvironmentKind::DarkProjection => "晦投影",
        EnvironmentKind::DualProjection => "明+晦双投影",
    }
}
