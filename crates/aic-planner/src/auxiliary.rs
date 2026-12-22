//! 外层离散附加需求汇总器：协调固定激活消耗，并分别调用独立的气体环境与明晦阵列核算模块。

use std::collections::BTreeMap;

use aic_data::{BuildingId, CATALOG, ItemId, RecipeId};

use crate::environment::{self, EnvironmentSummary};
use crate::error::PlanError;
use crate::formation::{self, FormationSummary};
use crate::request::EffectiveRules;
use crate::workload::{CEIL_EPS, checked_ceil};

/// 外层离散附加需求总汇总（固定激活消耗 + 独立环境核算 + 独立阵列核算）。
#[derive(Debug, Clone, Default)]
pub(crate) struct AuxiliarySummary {
    /// 按配方记录的固定激活消耗明细（走 `ActivationInput` 独立通道）。
    pub activation_by_recipe: BTreeMap<RecipeId, Vec<(ItemId, f64)>>,
    /// 气体环境激发设备的独立核算结果。
    pub environment: EnvironmentSummary,
    /// 明晦阵列与明晦炉来源设备的独立核算结果。
    pub formation: FormationSummary,
    /// 维持配方对应的整数运行台数（用于并入 BOM、依赖图与树视图）。
    pub maintenance_recipe_machines: BTreeMap<RecipeId, f64>,
    /// 需要回灌到上游需求链的全部附加原料需求（激活消耗 + 环境维持 + 阵列维持）。
    pub extra_demands: BTreeMap<ItemId, f64>,
}

impl AuxiliarySummary {
    /// 返回维持配方实际使用的设备建筑；按环境与阵列各自归属分别查询。
    pub fn maintenance_emitter(&self, recipe: RecipeId) -> Option<BuildingId> {
        self.environment
            .maintenance_emitter(recipe)
            .or_else(|| self.formation.maintenance_emitter(recipe))
    }
}

/// 按地区建筑上限扣减可用台数；若触发截断则返回 `(实际分配台数, Some(地区上限))`。
pub(crate) fn allocate_within_limit(
    building: BuildingId,
    required: u32,
    rules: &EffectiveRules,
    remaining_limits: &mut BTreeMap<BuildingId, u32>,
) -> (u32, Option<u32>) {
    let mut allocated = required;
    if let Some(remaining) = remaining_limits.get_mut(&building) {
        allocated = allocated.min(*remaining);
        *remaining = remaining.saturating_sub(allocated);
    }
    let capped_limit = (allocated < required)
        .then(|| rules.building_limits.get(&building).copied())
        .flatten();
    (allocated, capped_limit)
}

/// 根据当前各生产配方的运行台数，分别核算固定激活消耗、气体环境覆盖与明晦阵列需求。
pub(crate) fn compute_auxiliary_demands(
    recipe_machines: &BTreeMap<RecipeId, f64>,
    rules: &EffectiveRules,
) -> Result<AuxiliarySummary, PlanError> {
    let mut activation_by_recipe = BTreeMap::new();
    let mut extra_demands: BTreeMap<ItemId, f64> = BTreeMap::new();

    // 1. 核算每条带 `activation_inputs` 的配方的固定激活消耗（按向上取整台数、每台一路最低维持计）。
    for (&rid, &machines) in recipe_machines {
        if machines <= CEIL_EPS {
            continue;
        }
        let recipe = CATALOG.recipe(rid);
        if recipe.activation_inputs.is_empty() {
            continue;
        }
        let actual_machines = f64::from(checked_ceil(
            machines,
            &format!("配方「{}」激活设备台数", recipe.name),
        )?);
        let mut items = Vec::with_capacity(recipe.activation_inputs.len());
        for act in recipe.activation_inputs {
            let rate = actual_machines * act.per_min;
            if !rate.is_finite() {
                return Err(PlanError::NumericOverflow {
                    reason: format!("配方「{}」激活消耗速率溢出", recipe.name),
                });
            }
            items.push((act.item, rate));
            *extra_demands.entry(act.item).or_insert(0.0) += rate;
        }
        activation_by_recipe.insert(rid, items);
    }

    // 2. 分别运行独立的气体环境核算与明晦阵列核算（共享同一份地区建筑上限余量）。
    let mut remaining_limits = rules.building_limits.clone();
    let environment =
        environment::compute_environment_demands(recipe_machines, rules, &mut remaining_limits)?;
    let formation =
        formation::compute_formation_demands(recipe_machines, rules, &mut remaining_limits)?;

    // 3. 合并外层不动点回灌所需的附加原料与维持配方运行台数。
    let mut maintenance_recipe_machines: BTreeMap<RecipeId, f64> = BTreeMap::new();
    for (&item, &rate) in environment
        .extra_demands
        .iter()
        .chain(formation.extra_demands.iter())
    {
        *extra_demands.entry(item).or_insert(0.0) += rate;
    }
    for (&rid, &machines) in environment
        .maintenance_recipe_machines
        .iter()
        .chain(formation.maintenance_recipe_machines.iter())
    {
        *maintenance_recipe_machines.entry(rid).or_insert(0.0) += machines;
    }

    Ok(AuxiliarySummary {
        activation_by_recipe,
        environment,
        formation,
        maintenance_recipe_machines,
        extra_demands,
    })
}
