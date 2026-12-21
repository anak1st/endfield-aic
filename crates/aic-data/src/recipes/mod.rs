//! 配方与默认优先级领域静态数据模块。
//!
//! 内聚管理配方标识（`id`）、配方与环境依赖结构（`schema`）、显式默认优先级（`priorities`）
//! 以及按具体执行设备拆分的 24 份配方表（`machines`）。

pub mod composites;
pub mod formations;
pub mod id;
pub mod machines;
pub mod priorities;
pub mod schema;

pub use composites::{COMPOSITE_RECIPES, CompositeMember, CompositeRecipeDef};
pub use formations::{
    FORMATION_BELTS_PER_ZONE, FORMATION_CELLS_PER_BELT, FORMATION_CELLS_PER_ZONE,
    FORMATION_PLAN_MAX_BIPOLAR_PER_PAIR, FORMATION_PLAN_MAX_CHAIN_ZONES, FORMATION_RULES,
    FORMATION_ZONE_SIDE, formation_rule,
};
pub use id::RecipeId;
pub use machines::RECIPE_GROUPS;
pub use priorities::DEFAULT_PRIORITIES;
pub use schema::{
    ACTIVATION_RATE_MAX_PER_MIN, ACTIVATION_RATE_MIN_PER_MIN, EnvironmentKind,
    EnvironmentRequirement, FormationKind, FormationRequirement, FormationRule, PriorityRule,
    RecipeBuildings, RecipeDef, RecipeKind, RecipeOutcome, RecipeOutput,
};
