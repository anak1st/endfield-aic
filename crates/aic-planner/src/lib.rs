//! `aic-planner`：终末地工业区确定性优先级静态产线规划与依赖图分析引擎。
//!
//! 本库完全基于纯 Rust 与 `aic-data` 静态元数据，不依赖外部线性规划（LP/MILP）求解器：
//! - 支持按显式优先级链展开需求，并在触碰地区建筑上限（如武陵 `天有洪炉 ≤ 16 台`）时自动截断回退；
//! - 支持多产物副产抵扣与回收闭环（如 `惰性壤晶废液 → 提纯机`、`浊型辉铜气 → 提纯机`、`污水` 回用）；
//! - 支持自返料配方折算（如 `2阶阵列·衡` 20% 返料）与农作正增益循环收敛（如 `砂叶/锦草/荞花 ↔ 种子`）；
//! - 统一核算独立激活消耗（`activation_inputs`）与区域覆盖环境发射设备（`气体散布机`、`分影明晦炉`）。

pub mod cycle;
pub mod environment;
pub mod error;
pub mod graph;
pub mod report;
pub mod request;
pub mod resolver;

pub use environment::EnvironmentAllocation;
pub use error::PlanError;
pub use graph::{
    DependencyGraph, GraphEdge, GraphEdgeKind, GraphNode, GraphNodeKind, TreeFoldTag, TreeNode,
    TreeNodeKind,
};
pub use report::{
    BuildingBomEntry, ByproductSurplus, PlanResult, PlanWarning, PowerSummary, RecipeSummary,
    ResourceUsage, WarningLevel,
};
pub use request::{PlanRequest, PlanTarget};

use crate::request::EffectiveRules;

/// 执行确定性静态产线规划，生成依赖树、依赖图、设备 BOM、资源占比与诊断告警。
pub fn plan(request: &PlanRequest) -> Result<PlanResult, PlanError> {
    let rules = EffectiveRules::build(request)?;
    let solved = resolver::solve(request, &rules)?;
    let dep_graph = graph::build_graph(&solved);
    let tree_roots = graph::build_tree(&solved, &rules);
    Ok(report::build_report(&solved, &rules, dep_graph, tree_roots))
}
