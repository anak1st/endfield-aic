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
pub use formations::{FORMATION_RULES, formation_rule};
pub use id::RecipeId;
pub use machines::RECIPE_GROUPS;
pub use priorities::DEFAULT_PRIORITIES;
pub use schema::{
    EnvironmentEmission, EnvironmentKind, EnvironmentRequirement, FormationPhase,
    FormationPhaseRule, OutputBranch, PriorityRule, RecipeDef, RecipeKind,
};

/// 查询配方在离散仿真中的随机分支产出表（返回空切片表示确定性按 `RecipeDef::outputs` 产出）。
pub fn discrete_output_branches(recipe: RecipeId) -> &'static [OutputBranch] {
    match recipe {
        RecipeId::ReactBrightCupriumGas => machines::gas_reactor::BRIGHT_CUPRIUM_GAS_BRANCHES,
        _ => &[],
    }
}
