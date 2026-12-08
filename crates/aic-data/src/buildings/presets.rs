//! 建筑静态表的编译期模式切片、常用原型与物理端口辅助构造器。

use crate::buildings::{BuildingMode, BuildingRole, PlacementLayer, PortDef, PortFlow, PortKind};
use crate::common::Direction;

/// 标准不可跨越地面建筑放置层。
pub(crate) const LAYER_GROUND: PlacementLayer = PlacementLayer::Ground {
    allows_pipe_overhead: false,
};
/// 允许高架管道从上方跨越的地面放置层。
pub(crate) const LAYER_GROUND_PASSABLE: PlacementLayer = PlacementLayer::Ground {
    allows_pipe_overhead: true,
};
/// 高架管道层。
pub(crate) const LAYER_PIPE: PlacementLayer = PlacementLayer::OverheadPipe;

/// 常规单通道生产机原型（50 堆栈 × 6 输入槽 / 6 输出槽）。
pub(crate) const ROLE_MACHINE: BuildingRole = BuildingRole::Machine {
    slot_cap: 50,
    max_input_slots: 6,
    max_output_slots: 6,
};

/// 仅支持基础模式的常用模式切片。
pub(crate) const MODES_NORMAL: &[BuildingMode] = &[BuildingMode::Normal];
/// 支持基础模式与液体模式的常用模式切片。
pub(crate) const MODES_NORMAL_LIQUID: &[BuildingMode] =
    &[BuildingMode::Normal, BuildingMode::Liquid];
/// 支持基础模式与气体模式的常用模式切片。
pub(crate) const MODES_NORMAL_GAS: &[BuildingMode] = &[BuildingMode::Normal, BuildingMode::Gas];
/// 仅支持液体模式的常用模式切片。
pub(crate) const MODES_LIQUID: &[BuildingMode] = &[BuildingMode::Liquid];
/// 支持液体模式与气体模式的常用模式切片。
pub(crate) const MODES_LIQUID_GAS: &[BuildingMode] = &[BuildingMode::Liquid, BuildingMode::Gas];
/// 支持固体模式与气体模式的常用模式切片。
pub(crate) const MODES_SOLID_GAS: &[BuildingMode] = &[BuildingMode::Solid, BuildingMode::Gas];
/// 仅支持气体模式的常用模式切片。
pub(crate) const MODES_GAS: &[BuildingMode] = &[BuildingMode::Gas];

/// 构造全模式通用的传送带输入口。
pub(crate) const fn belt_in(x: u8, y: u8, dir: Direction) -> PortDef {
    PortDef {
        x,
        y,
        dir,
        kind: PortKind::Belt,
        flow: PortFlow::Input,
        mode: None,
        slot: None,
    }
}

/// 构造全模式通用的传送带输出口。
pub(crate) const fn belt_out(x: u8, y: u8, dir: Direction) -> PortDef {
    PortDef {
        x,
        y,
        dir,
        kind: PortKind::Belt,
        flow: PortFlow::Output,
        mode: None,
        slot: None,
    }
}

/// 构造支持独立选品配置的传送带输出口。
pub(crate) const fn belt_out_slotted(
    x: u8,
    y: u8,
    dir: Direction,
    slot: &'static str,
) -> PortDef {
    PortDef {
        x,
        y,
        dir,
        kind: PortKind::Belt,
        flow: PortFlow::Output,
        mode: None,
        slot: Some(slot),
    }
}

/// 构造全模式通用的管道原料输入口。
pub(crate) const fn pipe_in(x: u8, y: u8, dir: Direction) -> PortDef {
    PortDef {
        x,
        y,
        dir,
        kind: PortKind::Pipe,
        flow: PortFlow::Input,
        mode: None,
        slot: None,
    }
}

/// 构造全模式通用的管道激活口。
pub(crate) const fn pipe_activate(x: u8, y: u8, dir: Direction) -> PortDef {
    PortDef {
        x,
        y,
        dir,
        kind: PortKind::Pipe,
        flow: PortFlow::ActivationInput,
        mode: None,
        slot: None,
    }
}

/// 构造全模式通用的管道输出口。
pub(crate) const fn pipe_out(x: u8, y: u8, dir: Direction) -> PortDef {
    PortDef {
        x,
        y,
        dir,
        kind: PortKind::Pipe,
        flow: PortFlow::Output,
        mode: None,
        slot: None,
    }
}

/// 构造支持独立选品配置的管道输出口。
pub(crate) const fn pipe_out_slotted(
    x: u8,
    y: u8,
    dir: Direction,
    slot: &'static str,
) -> PortDef {
    PortDef {
        x,
        y,
        dir,
        kind: PortKind::Pipe,
        flow: PortFlow::Output,
        mode: None,
        slot: Some(slot),
    }
}

/// 构造仅在指定运行模式下启用的管道输入口。
pub(crate) const fn pipe_in_mode(x: u8, y: u8, dir: Direction, mode: BuildingMode) -> PortDef {
    PortDef {
        x,
        y,
        dir,
        kind: PortKind::Pipe,
        flow: PortFlow::Input,
        mode: Some(mode),
        slot: None,
    }
}

/// 构造仅在指定运行模式下启用的管道输出口。
pub(crate) const fn pipe_out_mode(x: u8, y: u8, dir: Direction, mode: BuildingMode) -> PortDef {
    PortDef {
        x,
        y,
        dir,
        kind: PortKind::Pipe,
        flow: PortFlow::Output,
        mode: Some(mode),
        slot: None,
    }
}
