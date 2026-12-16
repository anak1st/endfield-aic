//! 配方用量的统一表示：实体设备按台数，阵列按直穿格数与整带数。

use aic_data::{FORMATION_CELLS_PER_BELT, RecipeDef};
use serde::{Deserialize, Serialize};

/// 浮点取整容差，防止 `1.000000000001` 误向上取整为 `2`。
pub(crate) const CEIL_EPS: f64 = 1e-9;

/// 安全的向上取整。
pub(crate) fn safe_ceil(value: f64) -> u32 {
    if value <= CEIL_EPS {
        0
    } else {
        (value - CEIL_EPS).ceil().max(0.0) as u32
    }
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
        full_belts: u32,
    },
}

impl RecipeWorkload {
    /// 按配方类型把理论运行倍率换算为设备台数或阵列用量。
    pub(crate) fn from_recipe(recipe: &RecipeDef, units: f64) -> Self {
        if recipe.kind.is_formation() {
            Self::Array {
                exact_cells: units,
                full_belts: safe_ceil(units / f64::from(FORMATION_CELLS_PER_BELT)),
            }
        } else {
            Self::Equipment {
                exact_machines: units,
                actual_machines: safe_ceil(units),
            }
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
    pub fn full_belts(&self) -> Option<u32> {
        match self {
            Self::Array { full_belts, .. } => Some(*full_belts),
            Self::Equipment { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RecipeWorkload;
    use aic_data::{CATALOG, RecipeId};

    #[test]
    fn array_workload_rounds_cells_to_full_belts() {
        let recipe = CATALOG.recipe(RecipeId::FormEquiraniteT1);
        let one_cell = RecipeWorkload::from_recipe(recipe, 1.0);
        assert!(matches!(
            one_cell,
            RecipeWorkload::Array { full_belts: 1, .. }
        ));
        let one_zone = RecipeWorkload::from_recipe(recipe, 25.0);
        assert!(matches!(
            one_zone,
            RecipeWorkload::Array { full_belts: 5, .. }
        ));
    }

    #[test]
    fn equipment_workload_still_rounds_machine_count() {
        let recipe = CATALOG.recipe(RecipeId::MixXirconEffluent);
        let workload = RecipeWorkload::from_recipe(recipe, 1.6);
        assert_eq!(
            workload,
            RecipeWorkload::Equipment {
                exact_machines: 1.6,
                actual_machines: 2,
            }
        );
    }
}
