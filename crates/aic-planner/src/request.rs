//! 静态产线规划请求模型与规则合并逻辑。
//!
//! 负责承载用户输入的目标产物、所属地区、自定义配方优先级覆写、禁用配方、
//! 外部直供原料以及地区上限覆写，并将其与 `aic-data` 内置默认规则合并。

use std::collections::{BTreeMap, BTreeSet};

use aic_data::{BuildingId, BuildingMode, CATALOG, ItemId, ItemMatter, RecipeDef, RecipeId, RegionId};
use serde::{Deserialize, Serialize};

use crate::error::PlanError;

/// 单个目标产物的每分钟期望产出速率。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanTarget {
    /// 目标产物强类型标识。
    pub item: ItemId,
    /// 目标净产出速率（个/分钟）。
    pub rate_per_min: f64,
}

/// 静态产线规划请求。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanRequest {
    /// 目标工业地区（决定管道能力、资源配额与设备上限）。
    pub region: RegionId,
    /// 目标产物与期望净产出速率列表。
    pub targets: Vec<PlanTarget>,
    /// 中间或共享产物的稳态总产速控制项（锁定该物品全区稳态总产出速率）。
    #[serde(default)]
    pub production_targets: BTreeMap<ItemId, f64>,
    /// 用户自定义配方优先级链覆写（顺序由高到低，优先于内置默认优先级）。
    #[serde(default)]
    pub recipe_overrides: BTreeMap<ItemId, Vec<RecipeId>>,
    /// 用户显式禁用的配方集合。
    #[serde(default)]
    pub disabled_recipes: BTreeSet<RecipeId>,
    /// 视作外部已有库存直供的物品集合（不再向上展开生产链）。
    #[serde(default)]
    pub external_inputs: BTreeSet<ItemId>,
    /// 地区建筑数量上限覆写（`None` 表示取消对应上限）。
    #[serde(default)]
    pub building_limit_overrides: BTreeMap<BuildingId, Option<u32>>,
    /// 地区自然资源供应上限覆写（`None` 表示不设上限）。
    #[serde(default)]
    pub resource_limit_overrides: BTreeMap<ItemId, Option<f64>>,
    /// 是否强制执行地区设备数量上限截断回退（默认 `true`）。
    #[serde(default = "default_true")]
    pub enforce_building_limits: bool,
}

fn default_true() -> bool {
    true
}

impl PlanRequest {
    /// 构造一个指定地区与目标列表的默认规划请求。
    pub fn new(region: RegionId, targets: Vec<PlanTarget>) -> Self {
        Self {
            region,
            targets,
            production_targets: BTreeMap::new(),
            recipe_overrides: BTreeMap::new(),
            disabled_recipes: BTreeSet::new(),
            external_inputs: BTreeSet::new(),
            building_limit_overrides: BTreeMap::new(),
            resource_limit_overrides: BTreeMap::new(),
            enforce_building_limits: true,
        }
    }
}

/// 规则合并后的规划上下文（只读，供展开器与闭环求解器复用）。
#[derive(Debug, Clone)]
pub(crate) struct EffectiveRules {
    /// 当前地区标识。
    pub region: RegionId,
    /// 合并后的有效建筑上限（仅在 `enforce_building_limits` 为 `true` 时生效）。
    pub building_limits: BTreeMap<BuildingId, u32>,
    /// 合并后的自然资源供应上限（用于报表占比与超限告警）。
    pub resource_limits: BTreeMap<ItemId, f64>,
    /// 外部直供物品集合。
    pub external_inputs: BTreeSet<ItemId>,
    /// 仅作为其他配方副产物出现、无独立主生产路线的物品集合。
    pub byproduct_only_items: BTreeSet<ItemId>,
    /// 每个物品合并后的最终有序候选配方列表。
    pub candidates_by_item: BTreeMap<ItemId, Vec<RecipeId>>,
}

impl EffectiveRules {
    /// 校验请求并与 `aic-data` 默认规则合并，构建确定性规划规则上下文。
    pub fn build(request: &PlanRequest) -> Result<Self, PlanError> {
        if request.targets.is_empty() && request.production_targets.is_empty() {
            return Err(PlanError::EmptyTargets);
        }
        for target in &request.targets {
            if !target.rate_per_min.is_finite() || target.rate_per_min <= 0.0 {
                return Err(PlanError::InvalidTargetRate {
                    item: CATALOG.item(target.item).name,
                    rate: target.rate_per_min,
                });
            }
        }
        for (&item, &rate) in &request.production_targets {
            if !rate.is_finite() || rate <= 0.0 {
                return Err(PlanError::InvalidTargetRate {
                    item: CATALOG.item(item).name,
                    rate,
                });
            }
        }
        for (&item, &limit_opt) in &request.resource_limit_overrides {
            if let Some(limit) = limit_opt
                && (!limit.is_finite() || limit < 0.0)
            {
                return Err(PlanError::InvalidResourceLimit {
                    item: CATALOG.item(item).name,
                    limit,
                });
            }
        }

        // 校验用户自定义配方覆写均确实净产出对应物品。
        for (&item, recipes) in &request.recipe_overrides {
            for &rid in recipes {
                let r = CATALOG.recipe(rid);
                if r.output_rate_per_min(item) <= r.input_rate_per_min(item) {
                    return Err(PlanError::InvalidRecipeOverride {
                        item: CATALOG.item(item).name,
                        recipe: r.name,
                    });
                }
            }
        }

        let region_def = CATALOG.region(request.region);

        // 1. 合并设备上限。
        let mut building_limits = BTreeMap::new();
        if request.enforce_building_limits {
            for &(building, limit) in region_def.building_limits {
                building_limits.insert(building, limit);
            }
            for (&building, &override_opt) in &request.building_limit_overrides {
                match override_opt {
                    Some(limit) => {
                        building_limits.insert(building, limit);
                    }
                    None => {
                        building_limits.remove(&building);
                    }
                }
            }
        }

        // 2. 合并资源上限。
        let mut resource_limits = BTreeMap::new();
        for limit in region_def.resource_limits {
            resource_limits.insert(limit.item, limit.per_min);
        }
        for (&item, &override_opt) in &request.resource_limit_overrides {
            match override_opt {
                Some(limit) => {
                    resource_limits.insert(item, limit);
                }
                None => {
                    resource_limits.remove(&item);
                }
            }
        }

        // 3. 初筛地区允许的配方（排除禁用与不支持管道地区的流体/气体配方）。
        let mut allowed_recipes: BTreeSet<RecipeId> = CATALOG
            .recipes()
            .filter(|r| !request.disabled_recipes.contains(&r.id))
            .filter(|r| is_recipe_allowed_in_region(r, region_def.supports_pipes))
            .map(|r| r.id)
            .collect();

        // 4. 迭代剪枝依赖不可获取物品的配方。
        loop {
            let mut producible: BTreeSet<ItemId> = request.external_inputs.clone();
            for &rid in &allowed_recipes {
                let r = CATALOG.recipe(rid);
                for out in r.outputs {
                    if r.output_rate_per_min(out.item) > r.input_rate_per_min(out.item) {
                        producible.insert(out.item);
                    }
                }
            }

            let before = allowed_recipes.len();
            allowed_recipes.retain(|&rid| {
                let r = CATALOG.recipe(rid);
                // 若任意工艺输入或激活输入既非外部直供又没有任何允许配方产出，则该配方在当前地区不可执行。
                let inputs_ok = r.inputs.iter().all(|i| producible.contains(&i.item));
                let acts_ok = r
                    .activation_inputs
                    .iter()
                    .all(|a| producible.contains(&a.item));
                let env_ok = match r.environment {
                    Some(env) => {
                        let emitter = CATALOG.building(env.emitter);
                        region_def.supports_pipes
                            || emitter.modes.contains(&BuildingMode::Normal)
                    }
                    None => true,
                };
                inputs_ok && acts_ok && env_ok
            });
            if allowed_recipes.len() == before {
                break;
            }
        }

        // 5. 识别“仅由其他配方副产产生、无独立主生产配方”的物品集合（通用数据驱动判定）。
        let mut byproduct_only_items = BTreeSet::new();
        for &item in ItemId::ALL {
            if request.external_inputs.contains(&item) {
                continue;
            }
            let producers: Vec<&RecipeDef> = allowed_recipes
                .iter()
                .map(|&rid| CATALOG.recipe(rid))
                .filter(|r| r.output_rate_per_min(item) > r.input_rate_per_min(item))
                .collect();
            if producers.is_empty() {
                continue;
            }
            // 若该物品不存在单一产物配方且所有产它的配方均以其他物品为第一主产物，则判定为副产专属物品。
            let has_primary_producer = producers.iter().any(|r| {
                r.outputs.len() == 1 || r.outputs.first().is_some_and(|first| first.item == item)
            });
            if !has_primary_producer {
                byproduct_only_items.insert(item);
            }
        }

        // 6. 为所有物品构建最终有序候选配方链。
        let mut candidates_by_item = BTreeMap::new();
        for &item in ItemId::ALL {
            if request.external_inputs.contains(&item) {
                candidates_by_item.insert(item, Vec::new());
                continue;
            }
            let raw_order = match request.recipe_overrides.get(&item) {
                Some(custom) => custom.clone(),
                None => CATALOG.default_recipes_for(item),
            };
            let filtered: Vec<RecipeId> = raw_order
                .into_iter()
                .filter(|rid| allowed_recipes.contains(rid))
                .filter(|&rid| {
                    let r = CATALOG.recipe(rid);
                    r.output_rate_per_min(item) > r.input_rate_per_min(item)
                })
                .collect();
            candidates_by_item.insert(item, filtered);
        }

        Ok(Self {
            region: request.region,
            building_limits,
            resource_limits,
            external_inputs: request.external_inputs.clone(),
            byproduct_only_items,
            candidates_by_item,
        })
    }

    /// 获取某物品在当前规则下的候选配方列表（按优先级从高到低）。
    pub fn candidates(&self, item: ItemId) -> &[RecipeId] {
        self.candidates_by_item
            .get(&item)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// 判断某候选配方在生产 `target_item` 时是否受副产物供给池限流。
    ///
    /// 判定条件：该配方消耗至少一种副产专属物品 `B`，且后续候选中仍存在不依赖 `B` 的兜底配方。
    pub fn byproduct_limiting_inputs(
        &self,
        target_item: ItemId,
        candidate_idx: usize,
        recipe: &RecipeDef,
    ) -> Vec<(ItemId, f64)> {
        let later_candidates = &self.candidates(target_item)[candidate_idx + 1..];
        if later_candidates.is_empty() {
            return Vec::new();
        }
        let mut limiting = Vec::new();
        for input in recipe.inputs {
            if !self.byproduct_only_items.contains(&input.item) {
                continue;
            }
            let net_in =
                recipe.input_rate_per_min(input.item) - recipe.output_rate_per_min(input.item);
            if net_in <= 0.0 {
                continue;
            }
            let has_fallback_without_b = later_candidates.iter().any(|&later_rid| {
                let later = CATALOG.recipe(later_rid);
                later.input_rate_per_min(input.item) <= 0.0
            });
            if has_fallback_without_b {
                limiting.push((input.item, net_in));
            }
        }
        limiting
    }
}

/// 判断单条配方是否满足地区的基础物流能力要求（特别是管道与流体/气体支持）。
fn is_recipe_allowed_in_region(recipe: &RecipeDef, supports_pipes: bool) -> bool {
    if supports_pipes {
        return true;
    }
    if matches!(
        recipe.building_mode,
        Some(BuildingMode::Liquid | BuildingMode::Gas)
    ) {
        return false;
    }
    let default_building = CATALOG.building(recipe.default_building());
    if !default_building.modes.contains(&BuildingMode::Normal) {
        return false;
    }
    let uses_fluid_or_gas = recipe
        .inputs
        .iter()
        .map(|x| x.item)
        .chain(recipe.outputs.iter().map(|x| x.item))
        .chain(recipe.activation_inputs.iter().map(|x| x.item))
        .any(|id| {
            matches!(
                CATALOG.item(id).matter,
                ItemMatter::Liquid | ItemMatter::Gas
            )
        });
    !uses_fluid_or_gas
}
