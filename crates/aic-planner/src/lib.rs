//! `aic-planner`：确定性优先级静态产线规划与依赖图分析引擎。
//!
//! 职责：
//! - 按显式优先级链展开需求，并在触碰地区建筑上限时截断回退；
//! - 处理副产物抵扣、副产物回收、单配方自返料及正增益闭环收敛；
//! - 核算固定激活消耗与区域覆盖环境发射设备的维持消耗；
//! - 输出依赖树、依赖图、物品稳态速率、设备 BOM、资源占比与告警。

pub mod cycle;
pub mod environment;
pub mod error;
pub mod formation;
pub mod graph;
pub mod report;
pub mod request;
pub mod resolver;
pub mod workload;

pub use environment::{EnvironmentAllocation, FormationAllocation};
pub use error::PlanError;
pub use formation::{FormationItemLane, FormationLaneSummary};
pub use graph::{
    DependencyGraph, GraphEdge, GraphEdgeKind, GraphNode, GraphNodeKind, TreeFoldTag, TreeNode,
    TreeNodeKind, TreeRecipePart,
};
pub use report::{
    BuildingBomEntry, ByproductSurplus, ItemFlowRole, ItemFlowSummary, PlanResult, PlanWarning,
    PowerSummary, RecipeSummary, ResourceUsage, WarningLevel,
};
pub use request::{CustomCompositeRecipe, PlanRequest, PlanTarget, ProcessId};
pub use workload::RecipeWorkload;

use crate::request::EffectiveRules;

/// 执行确定性静态产线规划，生成依赖树、依赖图、设备 BOM、资源占比与诊断告警。
pub fn plan(request: &PlanRequest) -> Result<PlanResult, PlanError> {
    let rules = EffectiveRules::build(request)?;
    let solved = resolver::solve(request, &rules)?;
    let dep_graph = graph::build_graph(&solved);
    let tree_roots = graph::build_tree(&solved, &rules);
    Ok(report::build_report(&solved, &rules, dep_graph, tree_roots))
}
