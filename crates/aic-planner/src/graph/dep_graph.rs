//! 轻量依赖图构建器（节点、流量边与 Kahn 拓扑分层）。

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use aic_data::{BuildingId, CATALOG, ItemId, RecipeId, RecipeKind};
use serde::{Deserialize, Serialize};

use crate::EPS;
use crate::error::PlanError;
use crate::resolver::SolvedFlows;
use crate::workload::RecipeWorkload;

/// 依赖图节点类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GraphNodeKind {
    /// 源头资源采集节点。
    Extraction,
    /// 常规工艺制造或阵列转化节点。
    Crafting,
    /// 气体环境覆盖设备维持节点。
    EnvironmentMaintenance,
    /// 阵列来源设备维持节点。
    FormationMaintenance,
    /// 玩家指定外部输入的直供节点。
    ExternalSupply,
    /// 控产物料设定总产速低于下游需求形成的缺口节点。
    ControlledShortfall,
    /// 当前工艺与外部输入无法覆盖的供给缺口节点。
    UnmetDemand,
}

/// 依赖图中的单个逻辑节点（对应一条活跃原子配方或外部来源）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphNode {
    /// 节点紧凑整数索引。
    pub id: usize,
    /// 节点唯一文本键。
    pub key: String,
    /// 节点中文展示名称。
    pub label: String,
    /// 节点类别。
    pub kind: GraphNodeKind,
    /// 对应配方标识（外部直供或欠缺节点为 `None`）。
    pub recipe: Option<RecipeId>,
    /// 对应默认执行建筑标识。
    pub building: Option<BuildingId>,
    /// 配方用量：实体设备按台数，阵列按直穿格数与整带数；非配方节点为空。
    pub workload: Option<RecipeWorkload>,
    /// 拓扑分层深度（源头采集为 0，逐层向成品递增）。
    pub topo_layer: usize,
}

/// 依赖图有向边的流量语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GraphEdgeKind {
    /// 常规工艺主原料输送。
    CraftInput,
    /// 副产物回收抵扣输送。
    ByproductRecycle,
    /// 独立通道固定激活消耗。
    ActivationInput,
    /// 气体环境发射设备维持消耗。
    EnvironmentMaintenance,
    /// 阵列来源设备维持消耗。
    FormationMaintenance,
}

/// 依赖图中的单条有向物料流边（上游供给节点 → 下游消费节点）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphEdge {
    /// 上游供给节点索引。
    pub from: usize,
    /// 下游消费节点索引。
    pub to: usize,
    /// 输送物品标识。
    pub item: ItemId,
    /// 物品中文名称。
    pub item_name: String,
    /// 流量速率（个/分钟）。
    pub rate_per_min: f64,
    /// 流量语义分类。
    pub kind: GraphEdgeKind,
}

/// 完整的轻量依赖图。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DependencyGraph {
    /// 全量节点表。
    pub nodes: Vec<GraphNode>,
    /// 全量有向流量边。
    pub edges: Vec<GraphEdge>,
    /// 按 Kahn 拓扑分层分组的节点索引列表。
    pub topo_layers: Vec<Vec<usize>>,
}

/// 根据底层原子配方稳态解构建完整依赖图（含 Kahn 拓扑分层）。
pub(crate) fn build_graph(solved: &SolvedFlows) -> Result<DependencyGraph, PlanError> {
    let mut nodes: Vec<GraphNode> = Vec::new();
    let mut recipe_to_node: BTreeMap<RecipeId, usize> = BTreeMap::new();
    let mut external_to_node: BTreeMap<ItemId, usize> = BTreeMap::new();

    // 1. 注册全部活跃原子配方节点（生产 + 维持）。
    for (&rid, &machines) in &solved.recipe_machines {
        if machines <= EPS {
            continue;
        }
        let recipe = CATALOG.recipe(rid);
        let building =
            if recipe.kind.is_environment_maintenance() || recipe.kind.is_formation_maintenance() {
                solved
                    .auxiliary
                    .maintenance_emitter(rid)
                    .unwrap_or_else(|| recipe.default_building())
            } else {
                recipe.default_building()
            };
        let kind = match recipe.kind {
            RecipeKind::Extraction => GraphNodeKind::Extraction,
            RecipeKind::EnvironmentMaintenance { .. } => GraphNodeKind::EnvironmentMaintenance,
            RecipeKind::FormationMaintenance => GraphNodeKind::FormationMaintenance,
            _ => GraphNodeKind::Crafting,
        };
        let id = nodes.len();
        nodes.push(GraphNode {
            id,
            key: format!("r_{}", rid.as_str()),
            label: format!("{}（{}）", recipe.name, CATALOG.building(building).name),
            kind,
            recipe: Some(rid),
            building: Some(building),
            workload: Some(RecipeWorkload::from_recipe(recipe, machines)?),
            topo_layer: 0,
        });
        recipe_to_node.insert(rid, id);
    }

    // 2. 注册外部直供或未满足缺口源节点。
    let mut special_sources: BTreeSet<ItemId> = solved.external_supply.keys().copied().collect();
    special_sources.extend(solved.unmet_demands.keys().copied());
    special_sources.extend(solved.controlled_shortfalls.keys().copied());
    for item in special_sources {
        let id = nodes.len();
        let (kind, tag) = if solved.external_supply.contains_key(&item) {
            (GraphNodeKind::ExternalSupply, "外部直供")
        } else if solved.controlled_shortfalls.contains_key(&item) {
            (GraphNodeKind::ControlledShortfall, "控产缺口")
        } else {
            (GraphNodeKind::UnmetDemand, "供给缺口")
        };
        nodes.push(GraphNode {
            id,
            key: format!("ext_{}", item.as_str()),
            label: format!("{} [{}]", CATALOG.item(item).name, tag),
            kind,
            recipe: None,
            building: None,
            workload: None,
            topo_layer: 0,
        });
        external_to_node.insert(item, id);
    }

    // 3. 统计每种物品的各个供给节点及其产出速率。
    let suppliers = collect_item_suppliers(solved, &recipe_to_node, &external_to_node);

    // 4. 构建有向边：对每个消费节点的工艺输入、激活输入与维持输入按供给占比连边。
    let edges = build_graph_edges(solved, &recipe_to_node, &suppliers);

    // 5. Kahn 拓扑分层。
    let topo_layers = compute_topo_layers(&mut nodes, &edges);

    Ok(DependencyGraph {
        nodes,
        edges,
        topo_layers,
    })
}

/// 统计每种物品对应的供给节点列表：`(节点索引, 供给速率, 是否为副产物)`。
fn collect_item_suppliers(
    solved: &SolvedFlows,
    recipe_to_node: &BTreeMap<RecipeId, usize>,
    external_to_node: &BTreeMap<ItemId, usize>,
) -> BTreeMap<ItemId, Vec<(usize, f64, bool)>> {
    let mut suppliers: BTreeMap<ItemId, Vec<(usize, f64, bool)>> = BTreeMap::new();
    for (&rid, &machines) in &solved.prod_recipe_machines {
        if machines <= EPS {
            continue;
        }
        let Some(&node_id) = recipe_to_node.get(&rid) else {
            continue;
        };
        let recipe = CATALOG.recipe(rid);
        for (item, _) in recipe.expected_outputs() {
            let net_out = recipe.output_rate_per_min(item) - recipe.input_rate_per_min(item);
            if net_out > EPS {
                let is_byp = !recipe.has_primary_output(item);
                suppliers
                    .entry(item)
                    .or_default()
                    .push((node_id, machines * net_out, is_byp));
            }
        }
    }
    for (&item, &rate) in &solved.external_supply {
        if rate > EPS
            && let Some(&node_id) = external_to_node.get(&item)
        {
            suppliers
                .entry(item)
                .or_default()
                .push((node_id, rate, false));
        }
    }
    for (&item, &rate) in &solved.unmet_demands {
        if rate > EPS
            && let Some(&node_id) = external_to_node.get(&item)
        {
            suppliers
                .entry(item)
                .or_default()
                .push((node_id, rate, false));
        }
    }
    for (&item, sf) in &solved.controlled_shortfalls {
        if sf.shortfall > EPS
            && let Some(&node_id) = external_to_node.get(&item)
        {
            suppliers
                .entry(item)
                .or_default()
                .push((node_id, sf.shortfall, false));
        }
    }
    suppliers
}

/// 按供给占比为各消费节点生成合并后的有向物料流边。
fn build_graph_edges(
    solved: &SolvedFlows,
    recipe_to_node: &BTreeMap<RecipeId, usize>,
    suppliers: &BTreeMap<ItemId, Vec<(usize, f64, bool)>>,
) -> Vec<GraphEdge> {
    let mut edge_map: BTreeMap<(usize, usize, ItemId, GraphEdgeKind), f64> = BTreeMap::new();

    let mut add_consumer_edges =
        |to_node: usize, item: ItemId, demand: f64, base_kind: GraphEdgeKind| {
            let Some(sup_list) = suppliers.get(&item) else {
                return;
            };
            let total_sup: f64 = sup_list.iter().map(|(_, r, _)| *r).sum();
            if total_sup <= EPS {
                return;
            }
            for &(from_node, sup_rate, is_byp) in sup_list {
                if from_node == to_node {
                    continue;
                }
                let flow = demand * (sup_rate / total_sup);
                if flow <= EPS {
                    continue;
                }
                let kind = if is_byp && base_kind == GraphEdgeKind::CraftInput {
                    GraphEdgeKind::ByproductRecycle
                } else {
                    base_kind
                };
                *edge_map
                    .entry((from_node, to_node, item, kind))
                    .or_insert(0.0) += flow;
            }
        };

    for (&rid, &machines) in &solved.recipe_machines {
        if machines <= EPS {
            continue;
        }
        let Some(&to_node) = recipe_to_node.get(&rid) else {
            continue;
        };
        let recipe = CATALOG.recipe(rid);
        let base_kind = if recipe.kind.is_environment_maintenance() {
            GraphEdgeKind::EnvironmentMaintenance
        } else if recipe.kind.is_formation_maintenance() {
            GraphEdgeKind::FormationMaintenance
        } else {
            GraphEdgeKind::CraftInput
        };
        for input in recipe.inputs {
            let net_in =
                recipe.input_rate_per_min(input.item) - recipe.output_rate_per_min(input.item);
            if net_in > EPS {
                add_consumer_edges(to_node, input.item, machines * net_in, base_kind);
            }
        }
        if let Some(acts) = solved.auxiliary.activation_by_recipe.get(&rid) {
            for &(act_item, act_rate) in acts {
                if act_rate > EPS {
                    add_consumer_edges(to_node, act_item, act_rate, GraphEdgeKind::ActivationInput);
                }
            }
        }
    }

    edge_map
        .into_iter()
        .map(|((from, to, item, kind), rate_per_min)| GraphEdge {
            from,
            to,
            item,
            item_name: CATALOG.item(item).name.to_string(),
            rate_per_min,
            kind,
        })
        .collect()
}

/// 按 Kahn 算法对节点做拓扑分层并回填每个节点的 `topo_layer`。
fn compute_topo_layers(nodes: &mut [GraphNode], edges: &[GraphEdge]) -> Vec<Vec<usize>> {
    let n = nodes.len();
    let mut indeg = vec![0usize; n];
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut seen_pair = BTreeSet::new();
    for e in edges {
        if seen_pair.insert((e.from, e.to)) {
            adj[e.from].push(e.to);
            indeg[e.to] += 1;
        }
    }

    let mut queue = VecDeque::new();
    for (idx, &d) in indeg.iter().enumerate() {
        if d == 0 {
            queue.push_back(idx);
        }
    }

    let mut topo_layers: Vec<Vec<usize>> = Vec::new();
    let mut placed = vec![false; n];
    let mut layer_idx = 0usize;

    while !queue.is_empty() {
        let mut current_layer = Vec::new();
        for _ in 0..queue.len() {
            if let Some(u) = queue.pop_front() {
                placed[u] = true;
                nodes[u].topo_layer = layer_idx;
                current_layer.push(u);
                for &v in &adj[u] {
                    indeg[v] = indeg[v].saturating_sub(1);
                    if indeg[v] == 0 {
                        queue.push_back(v);
                    }
                }
            }
        }
        if !current_layer.is_empty() {
            topo_layers.push(current_layer);
            layer_idx += 1;
        }
    }

    let remaining: Vec<usize> = (0..n).filter(|&i| !placed[i]).collect();
    if !remaining.is_empty() {
        for &u in &remaining {
            nodes[u].topo_layer = layer_idx;
        }
        topo_layers.push(remaining);
    }

    topo_layers
}
