//! 基地实体工厂领域模块（独立于蓝图插件，承载实景摆放、空间网格展开与静态校验）。
//!
//! 职责拆分：
//! - `schema`：单座基地实体结构（`BaseFactory`）、建筑摆放、路径段与静态校验报告定义；
//! - `geometry`：2D 网格旋转变换、正交路径展开与声明式覆盖范围几何匹配；
//! - `grid`：2D 双层空间展开快照（`BaseGrid`，供终端预览与可视化渲染复用）；
//! - `validate`：双层空间碰撞、供电覆盖、开关合法性与地区上限静态校验。

pub mod device_rules;
pub mod geometry;
pub mod grid;
pub mod schema;
pub mod validate;

pub use device_rules::{
    InitialBufferModel, check_initial_item_acceptance, initial_items_buffer_model,
    validate_initial_items,
};

pub use geometry::{
    WorldRect, building_has_pipe_port, collect_power_ranges, expand_path, is_building_powered,
    is_building_unpowered, range_matches_footprint, range_world_rect, resolve_building_mode,
    rotate_footprint, rotate_point, rotate_rect,
};
pub use grid::{
    BaseGrid, DIR_EAST, DIR_NORTH, DIR_SOUTH, DIR_WEST, GridBuilding, GroundCell, PipeCell,
    dir_bit, inspect_factory,
};
pub use schema::{
    BaseFactory, BuildingPlacement, IssueCode, IssueSeverity, PathSegment, ValidationIssue,
    ValidationReport,
};
pub use validate::validate_factory;
