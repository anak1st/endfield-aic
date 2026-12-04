//! 地区与工业基地静态数据模块。
//!
//! 本领域内聚管理地区标识（`RegionId`）、地区与基地约束数据结构（`schema`）以及
//! 各地区的独立预设文件（先四号谷地、后武陵）。

pub mod id;
pub mod schema;
pub mod valley_iv;
pub mod wuling;

pub use id::RegionId;
pub use schema::{BaseAreaDef, BaseKind, RegionDef, WarehouseBusSpec};

/// 全量内置地区预设表（先四号谷地，后武陵）。
pub const REGIONS: &[RegionDef] = &[valley_iv::REGION, wuling::REGION];
