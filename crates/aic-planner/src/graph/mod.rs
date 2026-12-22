//! 轻量依赖图与统一多树视图构建器。
//!
//! - [`dep_graph`]：将底层原子配方稳态解整理为紧凑的 `DependencyGraph`（节点、流量边、Kahn 拓扑分层）；
//! - [`tree`]：按统一调度的工艺单元（原子 / 组合配方）构建多树视图 `Vec<TreeNode>`，
//!   自动将多处共用的非叶中间产物独立成树并按从下游到上游顺序排列。

mod dep_graph;
mod tree;

pub use dep_graph::{DependencyGraph, GraphEdge, GraphEdgeKind, GraphNode, GraphNodeKind};
pub use tree::{TreeFoldTag, TreeNode, TreeNodeKind, TreeRecipePart};

pub(crate) use dep_graph::build_graph;
pub(crate) use tree::build_tree;
