//! `aic-blueprint` —— 终末地工业蓝图文档库。
//!
//! 蓝图是一份可复用、不绑定具体基地的设计文档，由 `model` 模块中的三段数据组成：
//! - `Placement`（`blueprint.placement`）：建筑、传送带、管道与暗管配对，落位与校验只读这一段；
//! - `BlueprintInfo`（`blueprint.info`）：名称、图标、描述、作者与标签，只影响展示；
//! - `BlueprintRequirements`（`blueprint.requirements`）：适用基地、启动库存、箱内预装与对外接口，说明“用之前要知道什么”，不自动生效。
//!
//! 相关操作：
//! - `ops`：落位粘贴、旋转、框选提取与启动要求装配；
//! - `scenario`：按地区目录或多文件/通配符装配种子存档，处理基地身份但不属于蓝图文档本身。

pub mod error;
pub mod model;
mod ops;
pub mod scenario;

pub use error::BlueprintError;
pub use model::{
    Blueprint, BlueprintBounds, BlueprintBuilding, BlueprintIcon, BlueprintInfo,
    BlueprintRequirements, BlueprintScope, BoundaryFlow, BoundaryRequirement, CoreRequirement,
    Placement, StashRequirement, is_protocol_core,
};
pub use ops::StampOptions;
pub use scenario::{
    LoadedRegionBlueprints, load_region_blueprints, load_region_blueprints_from_specs,
};
