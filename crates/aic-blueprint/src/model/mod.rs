//! 蓝图文档模型：摆放本体、展示信息与启动要求。
//!
//! 职责拆分：
//! - `schema`：蓝图数据结构与核心判定；
//! - `document`：JSON 编解码与文件读写；
//! - `geometry`：包围盒计算、归一化与 90° 顺时针旋转；
//! - `validate`：结构完整性、可建性与引用校验。

mod document;
mod geometry;
mod schema;
mod validate;

pub use schema::{
    Blueprint, BlueprintBounds, BlueprintBuilding, BlueprintIcon, BlueprintInfo,
    BlueprintRequirements, BlueprintScope, BoundaryFlow, BoundaryRequirement, CoreRequirement,
    Placement, StashRequirement, is_protocol_core,
};
