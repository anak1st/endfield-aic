//! 配方与默认优先级领域静态数据模块。
//!
//! 内聚管理配方标识（`id`）、配方与环境依赖结构（`schema`）、显式默认优先级（`priorities`）
//! 以及按具体执行设备拆分的 19 份配方表（`by_building`）。

pub mod by_building;
pub mod id;
pub mod priorities;
pub mod schema;

pub use by_building::RECIPE_GROUPS;
pub use id::RecipeId;
pub use priorities::DEFAULT_PRIORITIES;
pub use schema::{
    EnvironmentKind, EnvironmentRequirement, PriorityRule, RecipeDef, RecipeKind,
};
