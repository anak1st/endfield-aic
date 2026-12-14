use crate::buildings::PlacementScope;
use crate::buildings::presets::{
    LAYER_GROUND, MODES_GAS, MODES_NORMAL, belt_in, belt_out, pipe_activate,
};
use crate::buildings::{
    BuildingCategory, BuildingDef, BuildingId, BuildingRange, BuildingRole, LocalRect, PortDef,
    PowerProfile, RangeEffect, RangeMatch,
};
use crate::common::{Direction, GameVersion};
use crate::recipes::RecipeId;

/// 气体散布机（3×3）：西侧 `(0,1) W` 气体激活口。
const PORTS_3X3_PIPE_ACTIVATE_WEST: &[PortDef] = &[pipe_activate(0, 1, Direction::West)];
/// 明晦炉 / 分影明晦炉（5×5）：北中 `(2,0) N` 息壤气激活口。
const PORTS_5X5_PIPE_ACTIVATE_NORTH: &[PortDef] = &[pipe_activate(2, 0, Direction::North)];
const PORTS_1X1_BELT: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_out(0, 0, Direction::South),
];

/// 气体散布机 13×13 气体覆盖区（要求目标建筑完整落入）。
const RANGES_GAS_DISPERSER: &[BuildingRange] = &[BuildingRange {
    rect: LocalRect {
        x: -5,
        y: -5,
        width: 13,
        height: 13,
    },
    match_rule: RangeMatch::Contains,
    effect: RangeEffect::GasField,
}];

/// 明晦炉单侧 5×5 投影区（东侧槽 0；与 5×5 炉体边缘间隔 4 格）。
const RANGES_FORGE_SINGLE: &[BuildingRange] = &[BuildingRange {
    rect: LocalRect {
        x: 9,
        y: 0,
        width: 5,
        height: 5,
    },
    match_rule: RangeMatch::BeltCells,
    effect: RangeEffect::LuminanceProjection { slot: 0 },
}];

/// 分影明晦炉双侧 5×5 投影区（东侧槽 0、南侧槽 1；各与炉体边缘间隔 4 格）。
const RANGES_FORGE_BIPOLAR: &[BuildingRange] = &[
    BuildingRange {
        rect: LocalRect {
            x: 9,
            y: 0,
            width: 5,
            height: 5,
        },
        match_rule: RangeMatch::BeltCells,
        effect: RangeEffect::LuminanceProjection { slot: 0 },
    },
    BuildingRange {
        rect: LocalRect {
            x: 0,
            y: 9,
            width: 5,
            height: 5,
        },
        match_rule: RangeMatch::BeltCells,
        effect: RangeEffect::LuminanceProjection { slot: 1 },
    },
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
        power: PowerProfile::SwitchablePassive,
        layer: LAYER_GROUND,
        role: BuildingRole::EnvironmentEmitter {
            planning_capacity: 4,
            default_maintenance_recipe: RecipeId::DisperseInergen,
        },
        placement: PlacementScope::Base,
        ports: PORTS_3X3_PIPE_ACTIVATE_WEST,
        ranges: RANGES_GAS_DISPERSER,
    },
    BuildingDef {
        id: BuildingId::ForgeOfLuminance,
        name: "明晦炉",
        category: BuildingCategory::Functional,
        introduced_in: GameVersion::V1_7,
        modes: MODES_GAS,
        width: 5,
        height: 5,
        power: PowerProfile::SwitchablePassive,
        layer: LAYER_GROUND,
        role: BuildingRole::EnvironmentEmitter {
            planning_capacity: 1,
            default_maintenance_recipe: RecipeId::RunForgeOfLuminance,
        },
        placement: PlacementScope::Base,
        ports: PORTS_5X5_PIPE_ACTIVATE_NORTH,
        ranges: RANGES_FORGE_SINGLE,
    },
    BuildingDef {
        id: BuildingId::ForgeOfLuminanceBipolar,
        name: "分影明晦炉",
        category: BuildingCategory::Functional,
        introduced_in: GameVersion::V1_7,
        modes: MODES_GAS,
        width: 5,
        height: 5,
        power: PowerProfile::SwitchablePassive,
        layer: LAYER_GROUND,
        role: BuildingRole::EnvironmentEmitter {
            planning_capacity: 2,
            default_maintenance_recipe: RecipeId::RunForgeOfLuminance,
        },
        placement: PlacementScope::Base,
        ports: PORTS_5X5_PIPE_ACTIVATE_NORTH,
        ranges: RANGES_FORGE_BIPOLAR,
    },
    BuildingDef {
        id: BuildingId::ArrayLightT4,
        name: "4阶阵列·明",
        category: BuildingCategory::Functional,
        introduced_in: GameVersion::V1_7,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        layer: LAYER_GROUND,
        role: BuildingRole::VirtualFormation,
        placement: PlacementScope::Base,
        ports: PORTS_1X1_BELT,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ArrayDarkT4,
        name: "4阶阵列·晦",
        category: BuildingCategory::Functional,
        introduced_in: GameVersion::V1_7,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        layer: LAYER_GROUND,
        role: BuildingRole::VirtualFormation,
        placement: PlacementScope::Base,
        ports: PORTS_1X1_BELT,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ArrayEquilibriumT1,
        name: "1阶阵列·衡",
        category: BuildingCategory::Functional,
        introduced_in: GameVersion::V1_7,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        layer: LAYER_GROUND,
        role: BuildingRole::VirtualFormation,
        placement: PlacementScope::Base,
        ports: PORTS_1X1_BELT,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ArrayEquilibriumT2,
        name: "2阶阵列·衡",
        category: BuildingCategory::Functional,
        introduced_in: GameVersion::V1_7,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        layer: LAYER_GROUND,
        role: BuildingRole::VirtualFormation,
        placement: PlacementScope::Base,
        ports: PORTS_1X1_BELT,
        ranges: &[],
    },
];
