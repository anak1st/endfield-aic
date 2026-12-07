use crate::buildings::{MODES_GAS, MODES_NORMAL, belt_in, belt_out, pipe_activate};
use crate::buildings::{BuildingCategory, BuildingDef, BuildingId, EnvironmentCoverage, OverflowPolicy, PortDef};
use crate::common::{Direction, GameVersion};
use crate::recipes::RecipeId;

/// 气体散布机（3×3）：西侧 `(0,1) W` 气体激活口。
const PORTS_3X3_PIPE_ACTIVATE_WEST: &[PortDef] = &[pipe_activate(0, 1, Direction::West)];
/// 分影明晦炉（5×5）：北中 `(2,0) N` 息壤气激活口。
const PORTS_5X5_PIPE_ACTIVATE_NORTH: &[PortDef] = &[pipe_activate(2, 0, Direction::North)];
const PORTS_1X1_BELT: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_out(0, 0, Direction::South),
];

/// 官方分类：功能设备（含环境散布、明晦投影设备及阵列区域）
pub const FUNCTIONAL_BUILDINGS: &[BuildingDef] = &[
    BuildingDef {
        id: BuildingId::GasDispersingUnit,
        name: "气体散布机",
        category: BuildingCategory::Functional,
        introduced_in: GameVersion::V1_4,
        modes: MODES_GAS,
        width: 3,
        height: 3,
        power_usage: 0,
        power_output: 0,
        ports: PORTS_3X3_PIPE_ACTIVATE_WEST,
        coverage: Some(EnvironmentCoverage {
            reach_x: 5,
            reach_y: 5,
            planning_capacity: 4,
            maintenance_recipe: RecipeId::DisperseInergen,
        }),
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::ForgeOfLuminance,
        name: "明晦炉",
        category: BuildingCategory::Functional,
        introduced_in: GameVersion::V1_7,
        modes: MODES_GAS,
        width: 5,
        height: 5,
        power_usage: 0,
        power_output: 0,
        ports: PORTS_5X5_PIPE_ACTIVATE_NORTH,
        coverage: Some(EnvironmentCoverage {
            reach_x: 5,
            reach_y: 5,
            planning_capacity: 1,
            maintenance_recipe: RecipeId::RunForgeOfLuminance,
        }),
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::ForgeOfLuminanceBipolar,
        name: "分影明晦炉",
        category: BuildingCategory::Functional,
        introduced_in: GameVersion::V1_7,
        modes: MODES_GAS,
        width: 5,
        height: 5,
        power_usage: 0,
        power_output: 0,
        ports: PORTS_5X5_PIPE_ACTIVATE_NORTH,
        coverage: Some(EnvironmentCoverage {
            reach_x: 5,
            reach_y: 5,
            planning_capacity: 2,
            maintenance_recipe: RecipeId::RunForgeOfLuminance,
        }),
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::ArrayLightT4,
        name: "4阶阵列·明",
        category: BuildingCategory::Functional,
        introduced_in: GameVersion::V1_7,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power_usage: 0,
        power_output: 0,
        ports: PORTS_1X1_BELT,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::ArrayDarkT4,
        name: "4阶阵列·晦",
        category: BuildingCategory::Functional,
        introduced_in: GameVersion::V1_7,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power_usage: 0,
        power_output: 0,
        ports: PORTS_1X1_BELT,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::ArrayEquilibriumT1,
        name: "1阶阵列·衡",
        category: BuildingCategory::Functional,
        introduced_in: GameVersion::V1_7,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power_usage: 0,
        power_output: 0,
        ports: PORTS_1X1_BELT,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
];
