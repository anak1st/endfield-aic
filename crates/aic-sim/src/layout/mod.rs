//! 基地声明式布局领域模块。
//!
//! 职责拆分：
//! - `schema`：纯内部 ID 的声明式 JSON 布局结构与校验报告定义；
//! - `geometry`：2D 网格旋转变换、正交路径展开与声明式覆盖范围几何匹配；
//! - `validate`：双层空间碰撞、供电覆盖、开关合法性与地区上限静态校验。

pub mod geometry;
pub mod schema;
pub mod validate;

pub use geometry::{
    WorldRect, collect_power_ranges, expand_path, range_matches_footprint, range_world_rect,
    resolve_building_mode, rotate_footprint, rotate_point, rotate_rect,
};
pub use schema::{
    BaseLayout, BuildingPlacement, PathSegment, ReactorOutputs, ValidationReport,
};
pub use validate::layout_validate;
