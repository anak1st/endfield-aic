//! 配方用量的统一表示：实体设备按台数，阵列按直穿格数与整带数。

use aic_data::{FORMATION_CELLS_PER_BELT, RecipeDef};
use serde::{Deserialize, Serialize};

use crate::error::PlanError;

/// 浮点取整容差，防止 `1.000000000001` 误向上取整为 `2`。
pub(crate) const CEIL_EPS: f64 = 1e-9;

/// 带溢出校验的向上取整；对非有限值、负值或超出 `u32::MAX` 的数值返回 `PlanError::NumericOverflow`。
pub(crate) fn checked_ceil(value: f64, context: &str) -> Result<u32, PlanError> {
    if !value.is_finite() || value < -CEIL_EPS {
        return Err(PlanError::NumericOverflow {
            reason: format!("{context}出现非法数值 {value}"),
        });
    }
    if value <= CEIL_EPS {
        return Ok(0);
    }
    let ceiled = (value - CEIL_EPS).ceil().max(0.0);
    if !ceiled.is_finite() || ceiled > f64::from(u32::MAX) {
        return Err(PlanError::NumericOverflow {
            reason: format!("{context}超出整数台数上限"),
        });
    }
    Ok(ceiled as u32)
}

/// 一条配方的理论用量及其可建造数量。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RecipeWorkload {
    /// 实体生产设备：理论台数与向上取整后的实际台数。
    Equipment {
        /// 理论设备台数。
        exact_machines: f64,
        /// 向上取整后的实际设备台数。
        actual_machines: u32,
    },
    /// 阵列直穿：理论格数与推荐摆法下的整带条数。
    Array {
        /// 理论直穿格数。
        exact_cells: f64,
        /// 按每条完整传送带占用五格向上取整后的整带条数。
        discrete_belts: u32,
    },
}

impl RecipeWorkload {
    /// 按配方类型把理论运行倍率换算为设备台数或阵列用量，并检查整数溢出。
    pub(crate) fn from_recipe(recipe: &RecipeDef, units: f64) -> Result<Self, PlanError> {
        if recipe.kind.is_formation() {
            Ok(Self::Array {
                exact_cells: units,
                discrete_belts: checked_ceil(
                    units / f64::from(FORMATION_CELLS_PER_BELT),
                    &format!("阵列配方「{}」整带数", recipe.name),
                )?,
            })
        } else {
            Ok(Self::Equipment {
                exact_machines: units,
                actual_machines: checked_ceil(units, &format!("配方「{}」设备台数", recipe.name))?,
            })
        }
    }

    /// 返回理论数量：设备台数或直穿格数。
    pub fn exact(&self) -> f64 {
        match self {
            Self::Equipment { exact_machines, .. } => *exact_machines,
            Self::Array { exact_cells, .. } => *exact_cells,
        }
    }

    /// 实体设备的向上取整台数；阵列用量返回 `None`。
    pub fn actual_machines(&self) -> Option<u32> {
        match self {
            Self::Equipment {
                actual_machines, ..
            } => Some(*actual_machines),
            Self::Array { .. } => None,
        }
    }

    /// 阵列按完整传送带凑整后的条数；实体设备返回 `None`。
    pub fn discrete_belts(&self) -> Option<u32> {
        match self {
            Self::Array { discrete_belts, .. } => Some(*discrete_belts),
            Self::Equipment { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RecipeWorkload;
    use aic_data::{CATALOG, RecipeId};

    /// 校验阵列按整带取整，实体设备仍按整机取整。
    #[test]
    fn workload_type_controls_rounding_to_belts_or_machines() {
        let recipe = CATALOG.recipe(RecipeId::FormEquiraniteT1);
        let one_cell = RecipeWorkload::from_recipe(recipe, 1.0).expect("1 格阵列应可换算");
        assert!(matches!(
            one_cell,
            RecipeWorkload::Array {
                discrete_belts: 1,
                ..
            }
        ));
        let one_zone = RecipeWorkload::from_recipe(recipe, 25.0).expect("25 格阵列应可换算");
        assert!(matches!(
            one_zone,
            RecipeWorkload::Array {
                discrete_belts: 5,
                ..
            }
        ));

        let recipe = CATALOG.recipe(RecipeId::MixXirconEffluent);
        let workload = RecipeWorkload::from_recipe(recipe, 1.6).expect("常规配方台数应可换算");
        assert_eq!(
            workload,
            RecipeWorkload::Equipment {
                exact_machines: 1.6,
                actual_machines: 2,
            }
        );
    }
}
