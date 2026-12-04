//! 结构化规划结果导出器（JSON / Mermaid / Graphviz DOT）。

use aic_planner::{GraphEdgeKind, GraphNodeKind, PlanResult};
use anyhow::{Context, Result};

use crate::render::tree::fmt_num;

/// 导出为带缩进的 JSON 字符串（可供后续 `aic sim --compare` 理论对照）。
pub fn export_json(result: &PlanResult) -> Result<String> {
    serde_json::to_string_pretty(result).context("序列化规划结果为 JSON 失败")
}

/// 导出为 Mermaid `flowchart LR` 文本。
pub fn export_mermaid(result: &PlanResult) -> String {
    let mut out = String::new();
    out.push_str("flowchart LR\n");

    for node in &result.graph.nodes {
        let count_label = if node.actual_machines > 0 {
            format!(" x{} (实建 {})", fmt_num(node.machines), node.actual_machines)
        } else {
            String::new()
        };
        let label = format!("{}{}", node.label, count_label).replace('"', "'");
        match node.kind {
            GraphNodeKind::Extraction => {
                out.push_str(&format!("    {}([\"{label}\"])\n", node.key));
            }
            GraphNodeKind::EnvironmentMaintenance => {
                out.push_str(&format!("    {}{{{{\"{label}\"}}}}\n", node.key));
            }
            GraphNodeKind::ExternalOrUnmet => {
                out.push_str(&format!("    {}[/\"{label}\"/]\n", node.key));
            }
            GraphNodeKind::Crafting => {
                out.push_str(&format!("    {}[\"{label}\"]\n", node.key));
            }
        }
    }

    for edge in &result.graph.edges {
        let from = &result.graph.nodes[edge.from].key;
        let to = &result.graph.nodes[edge.to].key;
        let tag = match edge.kind {
            GraphEdgeKind::CraftInput => "",
            GraphEdgeKind::ByproductRecycle => "副产 ",
            GraphEdgeKind::ActivationInput => "激活 ",
            GraphEdgeKind::EnvironmentMaintenance => "维持 ",
        };
        let arrow = match edge.kind {
            GraphEdgeKind::ByproductRecycle | GraphEdgeKind::ActivationInput => "-.->",
            _ => "-->",
        };
        out.push_str(&format!(
            "    {from} {arrow}|\"{tag}{} {}/min\"| {to}\n",
            edge.item_name,
            fmt_num(edge.rate_per_min)
        ));
    }

    out
}

/// 导出为 Graphviz DOT 图文本。
pub fn export_dot(result: &PlanResult) -> String {
    let mut out = String::new();
    out.push_str("digraph aic_plan {\n");
    out.push_str("    rankdir=LR;\n");
    out.push_str("    node [shape=box];\n");

    for node in &result.graph.nodes {
        let count_label = if node.actual_machines > 0 {
            format!("\\nx{} (实建 {})", fmt_num(node.machines), node.actual_machines)
        } else {
            String::new()
        };
        let label = format!("{}{}", node.label, count_label).replace('"', "'");
        let shape = match node.kind {
            GraphNodeKind::Extraction => "ellipse",
            GraphNodeKind::EnvironmentMaintenance => "hexagon",
            GraphNodeKind::ExternalOrUnmet => "parallelogram",
            GraphNodeKind::Crafting => "box",
        };
        out.push_str(&format!(
            "    {} [label=\"{label}\", shape={shape}];\n",
            node.key
        ));
    }

    for edge in &result.graph.edges {
        let from = &result.graph.nodes[edge.from].key;
        let to = &result.graph.nodes[edge.to].key;
        let style = match edge.kind {
            GraphEdgeKind::ByproductRecycle | GraphEdgeKind::ActivationInput => ", style=dashed",
            _ => "",
        };
        out.push_str(&format!(
            "    {from} -> {to} [label=\"{} {}/min\"{style}];\n",
            edge.item_name,
            fmt_num(edge.rate_per_min)
        ));
    }

    out.push_str("}\n");
    out
}
