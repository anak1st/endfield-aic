//! 建筑与设备领域静态数据模块。
//!
//! 内聚管理建筑标识（`id`）、端口/模式/覆盖结构（`schema`）以及严格按游戏内建造栏 8 大官方分类拆分的设备表
//! （物流设备、资源开采、仓库存取、基础生产、合成制造、电力供应、功能设备；战斗辅助保留于枚举扩展位）。
//! 本文件同时提供端口与模式组合的编译期辅助构造函数，减少重复样板代码。

pub mod advanced_manufacturing;
pub mod basic_production;
pub mod functional;
pub mod id;
pub mod logistics;
pub mod power;
pub mod resource_extraction;
pub mod schema;
pub mod warehouse;

pub use id::BuildingId;
pub use schema::{
    BuildingCategory, BuildingDef, BuildingMode, EnvironmentCoverage, OverflowPolicy, PortDef,
    PortFlow, PortKind, ProjectionKind,
};

use crate::common::Direction;

/// 按游戏内官方建筑分类顺序汇总的全量建筑分组表。
pub const BUILDING_GROUPS: &[&[BuildingDef]] = &[
    logistics::LOGISTICS_BUILDINGS,
    resource_extraction::RESOURCE_EXTRACTION_BUILDINGS,
    warehouse::WAREHOUSE_BUILDINGS,
    basic_production::BASIC_PRODUCTION_BUILDINGS,
    advanced_manufacturing::ADVANCED_MANUFACTURING_BUILDINGS,
    power::POWER_BUILDINGS,
    functional::FUNCTIONAL_BUILDINGS,
];

/// 仅支持基础模式的常用模式切片。
pub(crate) const MODES_NORMAL: &[BuildingMode] = &[BuildingMode::Normal];
/// 支持基础模式与液体模式的常用模式切片（如精炼炉、种植机、灌装机）。
pub(crate) const MODES_NORMAL_LIQUID: &[BuildingMode] =
    &[BuildingMode::Normal, BuildingMode::Liquid];
/// 支持基础模式与气体模式的常用模式切片（如塑型机）。
pub(crate) const MODES_NORMAL_GAS: &[BuildingMode] = &[BuildingMode::Normal, BuildingMode::Gas];
/// 仅支持液体模式的常用模式切片。
pub(crate) const MODES_LIQUID: &[BuildingMode] = &[BuildingMode::Liquid];
/// 支持液体模式与气体模式的常用模式切片（如提纯机、液气转化机、管道物流件）。
pub(crate) const MODES_LIQUID_GAS: &[BuildingMode] = &[BuildingMode::Liquid, BuildingMode::Gas];
/// 支持固体模式与气体模式的常用模式切片（如固气转化机）。
pub(crate) const MODES_SOLID_GAS: &[BuildingMode] = &[BuildingMode::Solid, BuildingMode::Gas];
/// 仅支持气体模式的常用模式切片（如气体收集泵、气体散布机、分影明晦炉）。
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
    }
}

/// 构造全模式通用的管道激活口（用于固定激活消耗，如 6/min 息壤气）。
pub(crate) const fn pipe_activate(x: u8, y: u8, dir: Direction) -> PortDef {
    PortDef {
        x,
        y,
        dir,
        kind: PortKind::Pipe,
        flow: PortFlow::ActivationInput,
        mode: None,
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
    }
}
