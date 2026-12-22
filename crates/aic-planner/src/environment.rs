//! 气体环境覆盖与环境激发设备（如气体散布机）核算模块。
//!
//! 根据生产配方所需的气体环境覆盖单元，折算激发设备整数台数、地区上限缺口与周期性维持气体消耗。

use std::collections::BTreeMap;

use aic_data::{
    BuildingId, CATALOG, EnvironmentEmitterDef, EnvironmentKind, ItemId, RecipeDef, RecipeId,
    environment_domain,
};
use serde::{Deserialize, Serialize};

use crate::auxiliary::allocate_within_limit;
use crate::error::PlanError;
use crate::request::EffectiveRules;
use crate::workload::{CEIL_EPS, checked_ceil};

/// 单类气体环境激发设备的规划分配明细。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnvironmentAllocation {
    /// 环境激发设备标识。
    pub emitter: BuildingId,
    /// 环境激发设备中文名称。
    pub emitter_name: String,
    /// 散布的气体环境类别中文名。
    pub label: String,
    /// 该环境设备执行的周期性维持配方标识。
    pub maintenance_recipe: RecipeId,
    /// 维持配方中文名称。
    pub maintenance_recipe_name: String,
    /// 所需激发设备整数台数。
    pub emitter_count: u32,
    /// 维持消耗明细（物品、总每分钟速率）。
    pub maintenance_inputs: Vec<(ItemId, f64)>,
}

/// 气体环境激发设备受地区建造上限截断后产生的台数缺口记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EnvironmentShortfall {
    /// 受限的环境激发设备标识。
    pub emitter: BuildingId,
    /// 气体环境类别中文名。
    pub label: String,
    /// 满足工艺需求理论所需激发设备台数。
    pub required_count: u32,
    /// 在地区上限内实际分配到的台数。
    pub allocated_count: u32,
    /// 地区允许该设备的建造上限。
    pub limit: u32,
}

/// 气体环境激发设备核算总结果。
#[derive(Debug, Clone, Default)]
pub(crate) struct EnvironmentSummary {
    /// 所有气体环境激发设备的分配列表。
    pub allocations: Vec<EnvironmentAllocation>,
    /// 环境激发设备受地区建造上限截断后的缺口列表。
    pub shortfalls: Vec<EnvironmentShortfall>,
    /// 环境维持配方对应的整数运行台数。
    pub maintenance_recipe_machines: BTreeMap<RecipeId, f64>,
    /// 环境维持消耗产生的附加原料需求。
    pub extra_demands: BTreeMap<ItemId, f64>,
}

impl EnvironmentSummary {
    /// 返回环境维持配方实际使用的激发设备建筑；无对应分配时返回 `None`。
    pub fn maintenance_emitter(&self, recipe: RecipeId) -> Option<BuildingId> {
        self.allocations
            .iter()
            .find(|allocation| allocation.maintenance_recipe == recipe)
            .map(|allocation| allocation.emitter)
    }
}

/// 根据各生产配方的运行台数核算气体环境覆盖需求、激发设备台数及维持原料消耗。
pub(crate) fn compute_environment_demands(
    recipe_machines: &BTreeMap<RecipeId, f64>,
    rules: &EffectiveRules,
    remaining_limits: &mut BTreeMap<BuildingId, u32>,
) -> Result<EnvironmentSummary, PlanError> {
    let required_by_kind = collect_environment_emitters(recipe_machines, rules)?;
    let mut summary = EnvironmentSummary::default();

    for (&kind, emitters) in &required_by_kind {
        for (&emitter, &required) in emitters {
            if required == 0 {
                continue;
            }
            let Some(emitter_def) = environment_domain(kind).emitter(emitter) else {
                continue;
            };
            let Some(maint_recipe) =
                environment_maintenance_recipe(emitter, emitter_def, kind, rules)
            else {
                continue;
            };
            let (allocated, capped_limit) =
                allocate_within_limit(emitter, required, rules, remaining_limits);
            if let Some(limit) = capped_limit {
                summary.shortfalls.push(EnvironmentShortfall {
                    emitter,
                    label: env_kind_label(kind).to_string(),
                    required_count: required,
                    allocated_count: allocated,
                    limit,
                });
            }
            if allocated == 0 {
                continue;
            }

            let building = CATALOG.building(emitter);
            let recipe: &RecipeDef = CATALOG.recipe(maint_recipe);
            let mut maintenance_inputs = Vec::with_capacity(recipe.inputs.len());
            for input in recipe.inputs {
                let rate = f64::from(allocated) * recipe.input_rate_per_min(input.item);
                maintenance_inputs.push((input.item, rate));
                *summary.extra_demands.entry(input.item).or_insert(0.0) += rate;
            }
            *summary
                .maintenance_recipe_machines
                .entry(maint_recipe)
                .or_insert(0.0) += f64::from(allocated);

            summary.allocations.push(EnvironmentAllocation {
                emitter,
                emitter_name: building.name.to_string(),
                label: env_kind_label(kind).to_string(),
                maintenance_recipe: maint_recipe,
                maintenance_recipe_name: recipe.name.to_string(),
                emitter_count: allocated,
                maintenance_inputs,
            });
        }
    }

    Ok(summary)
}

/// 按气体环境类别汇总所需的激发设备台数：`类别 -> 激发设备 -> 台数`。
fn collect_environment_emitters(
    recipe_machines: &BTreeMap<RecipeId, f64>,
    rules: &EffectiveRules,
) -> Result<BTreeMap<EnvironmentKind, BTreeMap<BuildingId, u32>>, PlanError> {
    let mut units_by_kind: BTreeMap<EnvironmentKind, BTreeMap<BuildingId, u32>> = BTreeMap::new();
    for (&rid, &machines) in recipe_machines {
        if machines <= CEIL_EPS {
            continue;
        }
        let recipe = CATALOG.recipe(rid);
        if recipe.kind.is_formation() {
            continue;
        }
        let Some(env) = recipe.environment else {
            continue;
        };
        let Some(emitter) = rules.environment_emitter(env.kind) else {
            continue;
        };
        let actual_machines =
            checked_ceil(machines, &format!("配方「{}」环境需求台数", recipe.name))?;
        let units = actual_machines
            .checked_mul(u32::from(env.units))
            .ok_or_else(|| PlanError::NumericOverflow {
                reason: format!("配方「{}」环境覆盖单元数溢出", recipe.name),
            })?;
        let slot = units_by_kind
            .entry(env.kind)
            .or_default()
            .entry(emitter)
            .or_insert(0);
        *slot = slot
            .checked_add(units)
            .ok_or_else(|| PlanError::NumericOverflow {
                reason: format!(
                    "环境设备「{}」覆盖需求总单元数溢出",
                    CATALOG.building(emitter).name
                ),
            })?;
    }

    let mut required_by_kind: BTreeMap<EnvironmentKind, BTreeMap<BuildingId, u32>> =
        BTreeMap::new();
    for (kind, emitters) in units_by_kind {
        for (emitter, units) in emitters {
            let capacity = environment_domain(kind)
                .emitter(emitter)
                .map_or(1, |def| u32::from(def.capacity).max(1));
            let needed = units.div_ceil(capacity);
            let slot = required_by_kind
                .entry(kind)
                .or_default()
                .entry(emitter)
                .or_insert(0);
            *slot = slot
                .checked_add(needed)
                .ok_or_else(|| PlanError::NumericOverflow {
                    reason: format!("环境设备「{}」所需台数溢出", CATALOG.building(emitter).name),
                })?;
        }
    }

    Ok(required_by_kind)
}

/// 从环境域能力表登记的顺序中，选择当前规则允许且散布环境匹配的维持配方。
fn environment_maintenance_recipe(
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
                && recipe.kind.emitted_environment() == Some(kind)
        })
}

/// 返回气体环境类别对应的中文名称。
fn env_kind_label(kind: EnvironmentKind) -> &'static str {
    match kind {
        EnvironmentKind::InertGas => "稳定环境",
        EnvironmentKind::AcidGas => "酸性环境",
        EnvironmentKind::WaterVapor => "湿润环境",
        EnvironmentKind::Xiragen => "息壤环境",
    }
}
