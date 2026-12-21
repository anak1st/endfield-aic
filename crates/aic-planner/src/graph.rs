//! 轻量依赖图与统一多树视图构建器。
//!
//! 职责：
//! 1. 将底层原子配方稳态解整理为紧凑的 `DependencyGraph`（节点、流量边、Kahn 拓扑分层）；
//! 2. 按规划器统一调度的工艺单元（原子配方 / 组合配方）构建统一多树 `Vec<TreeNode>`，
//!    自动将多处共用的非叶中间产物独立成树并按从下游到上游顺序排列。

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use aic_data::{BuildingId, CATALOG, ItemId, ItemMatter, RecipeId, RecipeKind};
use serde::{Deserialize, Serialize};

use crate::error::PlanError;
use crate::request::{EffectiveRules, ProcessId};
use crate::resolver::SolvedFlows;
use crate::workload::RecipeWorkload;

const EPS: f64 = 1e-9;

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

/// 依赖树节点来源类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TreeNodeKind {
    /// 常规物品需求节点（原子配方、组合配方或多路线聚合父节点）。
    Item,
    /// 同一物品拆分为多条工艺路线时的单条子路线。
    RecipeBranch,
    /// 独立激活消耗子节点。
    ActivationInput,
    /// 气体环境发射设备维持节点。
    EnvironmentEmitter,
    /// 阵列来源设备维持节点。
    FormationEmitter,
    /// 副产物回收抵扣叶节点。
    ByproductCredit,
    /// 外部直供或未满足缺口叶节点。
    ExternalOrUnmet,
}

/// 依赖树节点的折叠/状态标记。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TreeFoldTag {
    /// 完整展开节点，无折叠。
    None,
    /// 共享中间产物折叠引用 `(*)`。
    SharedRef,
    /// 命中闭环，停止递归展开 `(↻)`。
    CycleRef,
    /// 触碰地区建筑上限并已截断回退 `[触顶]`。
    Capped,
    /// 供给不足 `[缺口]`。
    Unmet,
}

/// 组合配方节点中的单条成员原子配方与设备台数明细。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TreeRecipePart {
    /// 成员原子配方标识。
    pub recipe: RecipeId,
    /// 成员配方中文名。
    pub recipe_name: String,
    /// 执行建筑标识。
    pub building: BuildingId,
    /// 建筑中文名。
    pub building_name: String,
    /// 该成员配方在本节点分摊的用量。
    pub workload: RecipeWorkload,
}

/// 面向无框线多列依赖树渲染的树节点。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TreeNode {
    /// 节点类别。
    pub kind: TreeNodeKind,
    /// 关联物品（环境维持汇总根节点为 `None`）。
    pub item: Option<ItemId>,
    /// 节点左侧展示标题。
    pub label: String,
    /// 当前分支分摊速率（个/分钟；无明确单一物品速率时为 `None`）。
    pub rate_per_min: Option<f64>,
    /// 物品形态（用于折算传送带 30/min 或管道 120/min）。
    pub matter: Option<ItemMatter>,
    /// 关联原子配方标识（组合配方或多路线聚合为 `None`）。
    pub recipe: Option<RecipeId>,
    /// 选用工艺中文名（原子配方名或组合配方名）。
    pub recipe_name: Option<String>,
    /// 关联执行建筑标识（组合配方为 `None`）。
    pub building: Option<BuildingId>,
    /// 建筑中文名。
    pub building_name: Option<String>,
    /// 原子配方分摊的用量：实体设备台数或阵列直穿格数。
    pub workload: Option<RecipeWorkload>,
    /// 组合配方节点包含的成员原子配方与台数明细（原子配方节点为空）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub combined_recipes: Vec<TreeRecipePart>,
    /// 本节点附带的折叠/状态标记。
    pub tag: TreeFoldTag,
    /// 可选补充备注。
    pub note: Option<String>,
    /// 子依赖节点列表。
    pub children: Vec<TreeNode>,
}

/// 根据底层原子配方稳态解构建完整依赖图（含 Kahn 拓扑分层）。
pub(crate) fn build_graph(solved: &SolvedFlows) -> Result<DependencyGraph, PlanError> {
    let mut nodes: Vec<GraphNode> = Vec::new();
    let mut recipe_to_node: BTreeMap<RecipeId, usize> = BTreeMap::new();
    let mut external_to_node: BTreeMap<ItemId, usize> = BTreeMap::new();

    // 1. 注册全部活跃原子配方节点（生产 + 环境维持）。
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

    // 4. 构建有向边：对每个消费节点的工艺输入、激活输入与环境维持输入按供给占比连边。
    let mut edge_map: BTreeMap<(usize, usize, ItemId, u8), (f64, GraphEdgeKind)> = BTreeMap::new();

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
                let kind_code = match kind {
                    GraphEdgeKind::CraftInput => 0,
                    GraphEdgeKind::ByproductRecycle => 1,
                    GraphEdgeKind::ActivationInput => 2,
                    GraphEdgeKind::EnvironmentMaintenance => 3,
                    GraphEdgeKind::FormationMaintenance => 4,
                };
                let entry = edge_map
                    .entry((from_node, to_node, item, kind_code))
                    .or_insert((0.0, kind));
                entry.0 += flow;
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

    let edges: Vec<GraphEdge> = edge_map
        .into_iter()
        .map(|((from, to, item, _), (rate_per_min, kind))| GraphEdge {
            from,
            to,
            item,
            item_name: CATALOG.item(item).name.to_string(),
            rate_per_min,
            kind,
        })
        .collect();

    // 5. Kahn 拓扑分层。
    let n = nodes.len();
    let mut indeg = vec![0usize; n];
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut seen_pair = BTreeSet::new();
    for e in &edges {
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

    Ok(DependencyGraph {
        nodes,
        edges,
        topo_layers,
    })
}

/// 构建面向无框线多列依赖树展示的统一多树根节点列表。
///
/// - 顶层目标产物、环境维持与被多处共用的非叶中间产物统一作为平级根节点输出；
/// - 原子配方与组合配方均作为统一工艺单元直接展开；
/// - 引用共享中间产物处直接折叠为 `(*) 见下`，各共享子树按从下游到上游顺序排在下方。
pub(crate) fn build_tree(
    solved: &SolvedFlows,
    rules: &EffectiveRules,
) -> Result<Vec<TreeNode>, PlanError> {
    let analysis = analyze_item_graph(solved, rules);
    let mut expanded_items: BTreeSet<ItemId> = BTreeSet::new();
    let mut roots = Vec::new();
    let mut emitted_roots: BTreeSet<ItemId> = BTreeSet::new();

    for (&item, &rate) in &solved.target_demands {
        let root_rate = solved
            .controlled_surplus
            .get(&item)
            .copied()
            .unwrap_or(rate)
            .max(rate);
        let mut ancestors = Vec::new();
        roots.push(expand_item_node(
            item,
            root_rate,
            solved,
            rules,
            &analysis,
            &mut ancestors,
            &mut expanded_items,
            None,
            false,
        )?);
        emitted_roots.insert(item);
    }

    // 未被任何下游消费的独立控产物料直接作为顶层树展开。
    for (&item, &surplus) in &solved.controlled_surplus {
        if emitted_roots.contains(&item) || analysis.hoisted_items.contains(&item) || surplus <= EPS
        {
            continue;
        }
        let mut ancestors = Vec::new();
        roots.push(expand_item_node(
            item,
            surplus,
            solved,
            rules,
            &analysis,
            &mut ancestors,
            &mut expanded_items,
            Some("[控产]"),
            false,
        )?);
    }

    // 若存在环境发射设备，紧接目标树附加「环境覆盖与维持」，使其引用的共享产物均位于下方。
    if !solved.auxiliary.environment_allocations.is_empty() {
        let mut env_children = Vec::new();
        for alloc in &solved.auxiliary.environment_allocations {
            let mut input_children = Vec::new();
            for &(gas_item, gas_rate) in &alloc.maintenance_inputs {
                let mut ancestors = Vec::new();
                input_children.push(expand_item_node(
                    gas_item,
                    gas_rate,
                    solved,
                    rules,
                    &analysis,
                    &mut ancestors,
                    &mut expanded_items,
                    None,
                    false,
                )?);
            }
            env_children.push(TreeNode {
                kind: TreeNodeKind::EnvironmentEmitter,
                item: None,
                label: format!("{}（{}）", alloc.emitter_name, alloc.label),
                rate_per_min: None,
                matter: None,
                recipe: Some(alloc.maintenance_recipe),
                recipe_name: Some(alloc.maintenance_recipe_name.clone()),
                building: Some(alloc.emitter),
                building_name: Some(alloc.emitter_name.clone()),
                workload: Some(RecipeWorkload::from_recipe(
                    CATALOG.recipe(alloc.maintenance_recipe),
                    f64::from(alloc.emitter_count),
                )?),
                combined_recipes: Vec::new(),
                tag: TreeFoldTag::None,
                note: Some("环境维持".to_string()),
                children: input_children,
            });
        }
        roots.push(TreeNode {
            kind: TreeNodeKind::EnvironmentEmitter,
            item: None,
            label: "环境覆盖与维持".to_string(),
            rate_per_min: None,
            matter: None,
            recipe: None,
            recipe_name: None,
            building: None,
            building_name: None,
            workload: None,
            combined_recipes: Vec::new(),
            tag: TreeFoldTag::None,
            note: None,
            children: env_children,
        });
    }

    // 若存在阵列来源设备，单独附加「阵列来源与维持」树。
    if !solved.auxiliary.formation_allocations.is_empty() {
        let mut formation_children = Vec::new();
        for alloc in &solved.auxiliary.formation_allocations {
            let mut input_children = Vec::new();
            for &(gas_item, gas_rate) in &alloc.maintenance_inputs {
                let mut ancestors = Vec::new();
                input_children.push(expand_item_node(
                    gas_item,
                    gas_rate,
                    solved,
                    rules,
                    &analysis,
                    &mut ancestors,
                    &mut expanded_items,
                    None,
                    false,
                )?);
            }
            formation_children.push(TreeNode {
                kind: TreeNodeKind::FormationEmitter,
                item: None,
                label: format!("{}（{}）", alloc.emitter_name, alloc.label),
                rate_per_min: None,
                matter: None,
                recipe: Some(alloc.maintenance_recipe),
                recipe_name: Some(alloc.maintenance_recipe_name.clone()),
                building: Some(alloc.emitter),
                building_name: Some(alloc.emitter_name.clone()),
                workload: Some(RecipeWorkload::from_recipe(
                    CATALOG.recipe(alloc.maintenance_recipe),
                    f64::from(alloc.emitter_count),
                )?),
                combined_recipes: Vec::new(),
                tag: TreeFoldTag::None,
                note: Some("阵列维持".to_string()),
                children: input_children,
            });
        }
        roots.push(TreeNode {
            kind: TreeNodeKind::FormationEmitter,
            item: None,
            label: "阵列来源与维持".to_string(),
            rate_per_min: None,
            matter: None,
            recipe: None,
            recipe_name: None,
            building: None,
            building_name: None,
            workload: None,
            combined_recipes: Vec::new(),
            tag: TreeFoldTag::None,
            note: None,
            children: formation_children,
        });
    }

    // 共享中间产物独立成树，按从下游到上游的依赖顺序追加在同一多树列表中。
    for &item in &analysis.hoisted_order {
        let gross_total = item_total_supply(item, solved, rules);
        if gross_total <= EPS {
            continue;
        }
        let cycle_mult = *analysis.cycle_ratios.get(&item).unwrap_or(&1.0);
        let root_rate = gross_total / cycle_mult;
        let mut ancestors = Vec::new();
        let mut node = expand_item_node(
            item,
            root_rate,
            solved,
            rules,
            &analysis,
            &mut ancestors,
            &mut expanded_items,
            None,
            true,
        )?;
        let summary_note = build_shared_root_note(item, solved, &analysis);
        node.note = match (summary_note, node.note) {
            (Some(a), Some(b)) => Some(format!("{a} · {b}")),
            (Some(a), None) => Some(a),
            (None, b) => b,
        };
        roots.push(node);
    }

    Ok(roots)
}

/// 递归展开单个物品分支，按该物品在全局解中的供给构成（副产抵扣 + 各顺位工艺 + 外部/缺口）等比分摊。
#[allow(clippy::too_many_arguments)]
fn expand_item_node(
    item: ItemId,
    branch_rate: f64,
    solved: &SolvedFlows,
    rules: &EffectiveRules,
    analysis: &ItemTreeAnalysis,
    ancestors: &mut Vec<ItemId>,
    expanded_items: &mut BTreeSet<ItemId>,
    prefix_label: Option<&str>,
    is_hoisted_root: bool,
) -> Result<TreeNode, PlanError> {
    let item_def = CATALOG.item(item);
    let label = match prefix_label {
        Some(prefix) => format!("{prefix} {}", item_def.name),
        None => item_def.name.to_string(),
    };

    // 1. 环路检测：若该物品已在当前递归祖先链上，立即折叠。
    if ancestors.contains(&item) {
        return Ok(TreeNode {
            kind: TreeNodeKind::Item,
            item: Some(item),
            label,
            rate_per_min: Some(branch_rate),
            matter: Some(item_def.matter()),
            recipe: None,
            recipe_name: None,
            building: None,
            building_name: None,
            workload: None,
            combined_recipes: Vec::new(),
            tag: TreeFoldTag::CycleRef,
            note: Some("闭环回流".to_string()),
            children: Vec::new(),
        });
    }

    // 2. 独立抽取的共享中间产物：引用处直接折叠指向下方独立树。
    if !is_hoisted_root && analysis.hoisted_items.contains(&item) {
        return Ok(TreeNode {
            kind: TreeNodeKind::Item,
            item: Some(item),
            label,
            rate_per_min: Some(branch_rate),
            matter: Some(item_def.matter()),
            recipe: None,
            recipe_name: None,
            building: None,
            building_name: None,
            workload: None,
            combined_recipes: Vec::new(),
            tag: TreeFoldTag::SharedRef,
            note: Some("见下".to_string()),
            children: Vec::new(),
        });
    }

    // 3. 收集该物品在全局解中的所有供给份额。
    let byp_used = *solved.byproduct_used.get(&item).unwrap_or(&0.0);
    let ext_sup = *solved.external_supply.get(&item).unwrap_or(&0.0);
    let unmet = *solved.unmet_demands.get(&item).unwrap_or(&0.0)
        + solved
            .controlled_shortfalls
            .get(&item)
            .map_or(0.0, |sf| sf.shortfall);

    let process_shares = collect_process_shares(item, solved, rules);

    let total_supply =
        byp_used + ext_sup + unmet + process_shares.iter().map(|(_, r, _)| *r).sum::<f64>();

    let cycle_mult = *analysis.cycle_ratios.get(&item).unwrap_or(&1.0);
    let effective_gross_rate = branch_rate * cycle_mult;

    let is_simple_leaf = is_simple_leaf_shares(byp_used, ext_sup, unmet, &process_shares, rules);

    // 4. 兜底折叠：未被抽取但已在其他位置展开的非叶节点，仍折叠避免重复展开。
    if !is_simple_leaf && !is_hoisted_root && expanded_items.contains(&item) {
        return Ok(TreeNode {
            kind: TreeNodeKind::Item,
            item: Some(item),
            label,
            rate_per_min: Some(branch_rate),
            matter: Some(item_def.matter()),
            recipe: None,
            recipe_name: None,
            building: None,
            building_name: None,
            workload: None,
            combined_recipes: Vec::new(),
            tag: TreeFoldTag::SharedRef,
            note: Some("见上".to_string()),
            children: Vec::new(),
        });
    }

    if !is_simple_leaf {
        expanded_items.insert(item);
    }

    // 5. 单一来源情形：直接扁平挂在当前物品行上。
    let source_count = usize::from(byp_used > EPS)
        + usize::from(ext_sup > EPS)
        + usize::from(unmet > EPS)
        + process_shares.len();

    if source_count == 0 || (source_count == 1 && (ext_sup > EPS || unmet > EPS)) {
        let is_ext = ext_sup > EPS;
        return Ok(TreeNode {
            kind: TreeNodeKind::ExternalOrUnmet,
            item: Some(item),
            label,
            rate_per_min: Some(branch_rate),
            matter: Some(item_def.matter()),
            recipe: None,
            recipe_name: Some(
                if is_ext {
                    "外部直供"
                } else {
                    "供给缺口"
                }
                .to_string(),
            ),
            building: None,
            building_name: None,
            workload: None,
            combined_recipes: Vec::new(),
            tag: if is_ext {
                TreeFoldTag::None
            } else {
                TreeFoldTag::Unmet
            },
            note: None,
            children: Vec::new(),
        });
    }

    if source_count == 1 && byp_used > EPS {
        return Ok(TreeNode {
            kind: TreeNodeKind::ByproductCredit,
            item: Some(item),
            label,
            rate_per_min: Some(branch_rate),
            matter: Some(item_def.matter()),
            recipe: None,
            recipe_name: Some("副产物抵扣".to_string()),
            building: None,
            building_name: None,
            workload: None,
            combined_recipes: Vec::new(),
            tag: TreeFoldTag::None,
            note: None,
            children: Vec::new(),
        });
    }

    if source_count == 1 && process_shares.len() == 1 {
        let (pid, total_out, total_scale) = &process_shares[0];
        let ratio = if *total_out > EPS {
            effective_gross_rate / *total_out
        } else {
            0.0
        };
        let branch_scale = *total_scale * ratio;
        return build_process_tree_node(
            TreeNodeKind::Item,
            item,
            label,
            branch_rate,
            effective_gross_rate,
            cycle_mult,
            pid,
            branch_scale,
            solved,
            rules,
            analysis,
            ancestors,
            expanded_items,
        );
    }

    // 6. 多来源拆分情形。
    let ratio = if total_supply > EPS {
        effective_gross_rate / total_supply
    } else {
        0.0
    };
    let mut children = Vec::new();
    ancestors.push(item);

    if byp_used > EPS {
        children.push(TreeNode {
            kind: TreeNodeKind::ByproductCredit,
            item: Some(item),
            label: format!("{} [副产抵扣]", item_def.name),
            rate_per_min: Some(byp_used * ratio),
            matter: Some(item_def.matter()),
            recipe: None,
            recipe_name: Some("副产物抵扣".to_string()),
            building: None,
            building_name: None,
            workload: None,
            combined_recipes: Vec::new(),
            tag: TreeFoldTag::None,
            note: None,
            children: Vec::new(),
        });
    }

    for (pid, out_rate, total_scale) in &process_shares {
        let proc_def = rules.process(pid);
        let sub_rate = *out_rate * ratio;
        let sub_scale = *total_scale * ratio;
        children.push(build_process_tree_node(
            TreeNodeKind::RecipeBranch,
            item,
            format!("路线：{}", proc_def.name),
            sub_rate,
            sub_rate,
            1.0,
            pid,
            sub_scale,
            solved,
            rules,
            analysis,
            ancestors,
            expanded_items,
        )?);
    }

    if ext_sup > EPS {
        children.push(TreeNode {
            kind: TreeNodeKind::ExternalOrUnmet,
            item: Some(item),
            label: format!("{} [外部直供]", item_def.name),
            rate_per_min: Some(ext_sup * ratio),
            matter: Some(item_def.matter()),
            recipe: None,
            recipe_name: Some("外部直供".to_string()),
            building: None,
            building_name: None,
            workload: None,
            combined_recipes: Vec::new(),
            tag: TreeFoldTag::None,
            note: None,
            children: Vec::new(),
        });
    }

    if unmet > EPS {
        let is_ctrl_shortfall = solved.controlled_shortfalls.contains_key(&item);
        children.push(TreeNode {
            kind: TreeNodeKind::ExternalOrUnmet,
            item: Some(item),
            label: format!("{} [缺口]", item_def.name),
            rate_per_min: Some(unmet * ratio),
            matter: Some(item_def.matter()),
            recipe: None,
            recipe_name: Some(
                if is_ctrl_shortfall {
                    "控产缺口"
                } else {
                    "供给缺口"
                }
                .to_string(),
            ),
            building: None,
            building_name: None,
            workload: None,
            combined_recipes: Vec::new(),
            tag: TreeFoldTag::Unmet,
            note: Some(
                if is_ctrl_shortfall {
                    "低于控产设定"
                } else {
                    "需副产或外部补足"
                }
                .to_string(),
            ),
            children: Vec::new(),
        });
    }

    ancestors.pop();

    Ok(TreeNode {
        kind: TreeNodeKind::Item,
        item: Some(item),
        label,
        rate_per_min: Some(branch_rate),
        matter: Some(item_def.matter()),
        recipe: None,
        recipe_name: Some("多路线合并".to_string()),
        building: None,
        building_name: None,
        workload: None,
        combined_recipes: Vec::new(),
        tag: TreeFoldTag::None,
        note: None,
        children,
    })
}

/// 将单个工艺单元（原子配方或组合配方）展开为树节点。
#[allow(clippy::too_many_arguments)]
fn build_process_tree_node(
    kind: TreeNodeKind,
    item: ItemId,
    label: String,
    branch_rate: f64,
    effective_gross_rate: f64,
    cycle_mult: f64,
    pid: &ProcessId,
    branch_scale: f64,
    solved: &SolvedFlows,
    rules: &EffectiveRules,
    analysis: &ItemTreeAnalysis,
    ancestors: &mut Vec<ItemId>,
    expanded_items: &mut BTreeSet<ItemId>,
) -> Result<TreeNode, PlanError> {
    let item_def = CATALOG.item(item);
    let proc_def = rules.process(pid);

    let push_self = kind == TreeNodeKind::Item;
    if push_self {
        ancestors.push(item);
    }
    let children = expand_process_inputs(
        pid,
        branch_scale,
        solved,
        rules,
        analysis,
        ancestors,
        expanded_items,
    )?;
    if push_self {
        ancestors.pop();
    }

    let trunc = solved
        .truncations
        .iter()
        .find(|t| t.item == item && t.process == *pid);

    let (recipe, building, building_name, workload, combined_recipes, self_ret_note) = match pid {
        ProcessId::Atomic(rid) => {
            let r = CATALOG.recipe(*rid);
            let b = r.default_building();
            (
                Some(*rid),
                Some(b),
                Some(CATALOG.building(b).name.to_string()),
                Some(RecipeWorkload::from_recipe(r, branch_scale)?),
                Vec::new(),
                self_return_note(r),
            )
        }
        ProcessId::Composite(_) => {
            let mut parts = Vec::with_capacity(proc_def.members.len());
            for &(rid, ratio) in &proc_def.members {
                let r = CATALOG.recipe(rid);
                let b = r.default_building();
                parts.push(TreeRecipePart {
                    recipe: rid,
                    recipe_name: r.name.to_string(),
                    building: b,
                    building_name: CATALOG.building(b).name.to_string(),
                    workload: RecipeWorkload::from_recipe(r, branch_scale * ratio)?,
                });
            }
            (None, None, None, None, parts, None)
        }
    };

    let note = if let Some(t) = trunc {
        Some(format!("上限 {} 台截断", t.limit))
    } else if cycle_mult > 1.0 + 1e-4 {
        Some(format!("闭环毛产 {:.0}/min", effective_gross_rate))
    } else {
        self_ret_note
    };

    Ok(TreeNode {
        kind,
        item: Some(item),
        label,
        rate_per_min: Some(branch_rate),
        matter: Some(item_def.matter()),
        recipe,
        recipe_name: Some(proc_def.name.clone()),
        building,
        building_name,
        workload,
        combined_recipes,
        tag: if trunc.is_some() {
            TreeFoldTag::Capped
        } else {
            TreeFoldTag::None
        },
        note,
        children,
    })
}

/// 展开单个工艺单元（原子或组合）的外部工艺输入与独立激活输入。
#[allow(clippy::too_many_arguments)]
fn expand_process_inputs(
    pid: &ProcessId,
    branch_scale: f64,
    solved: &SolvedFlows,
    rules: &EffectiveRules,
    analysis: &ItemTreeAnalysis,
    ancestors: &mut Vec<ItemId>,
    expanded_items: &mut BTreeSet<ItemId>,
) -> Result<Vec<TreeNode>, PlanError> {
    let proc_def = rules.process(pid);
    let mut children = Vec::new();

    for &(in_item, net_in) in &proc_def.net_inputs {
        if net_in > EPS {
            children.push(expand_item_node(
                in_item,
                branch_scale * net_in,
                solved,
                rules,
                analysis,
                ancestors,
                expanded_items,
                None,
                false,
            )?);
        }
    }

    // 合并各成员原子配方按本分支台数占比分摊的独立激活消耗。
    let mut act_order: Vec<ItemId> = Vec::new();
    let mut act_totals: BTreeMap<ItemId, f64> = BTreeMap::new();
    for &(rid, ratio) in &proc_def.members {
        let branch_m = branch_scale * ratio;
        let total_m = *solved.prod_recipe_machines.get(&rid).unwrap_or(&0.0);
        if let Some(acts) = solved.auxiliary.activation_by_recipe.get(&rid) {
            let share = if total_m > EPS {
                (branch_m / total_m).clamp(0.0, 1.0)
            } else {
                1.0
            };
            for &(act_item, total_act_rate) in acts {
                let act_rate = total_act_rate * share;
                if act_rate > EPS {
                    if !act_totals.contains_key(&act_item) {
                        act_order.push(act_item);
                    }
                    *act_totals.entry(act_item).or_insert(0.0) += act_rate;
                }
            }
        }
    }

    for act_item in act_order {
        let act_rate = act_totals[&act_item];
        let mut node = expand_item_node(
            act_item,
            act_rate,
            solved,
            rules,
            analysis,
            ancestors,
            expanded_items,
            Some("[激活]"),
            false,
        )?;
        node.kind = TreeNodeKind::ActivationInput;
        children.push(node);
    }

    Ok(children)
}

/// 依赖树共享节点分析结果。
struct ItemTreeAnalysis {
    /// 正增益闭环物品的「毛产量 / 净外供量」系数。
    cycle_ratios: BTreeMap<ItemId, f64>,
    /// 需独立成树的共享中间产物集合。
    hoisted_items: BTreeSet<ItemId>,
    /// 共享中间产物从下游到上游的确定性展示顺序。
    hoisted_order: Vec<ItemId>,
    /// 每个物品被下游工艺内部消耗的总速率（不含同环回流）。
    internal_demand_rates: BTreeMap<ItemId, f64>,
}

/// 收集某个物品在当前解中的主工艺供给份额列表。
fn collect_process_shares(
    item: ItemId,
    solved: &SolvedFlows,
    rules: &EffectiveRules,
) -> Vec<(ProcessId, f64, f64)> {
    let mut shares: Vec<(ProcessId, f64, f64)> = Vec::new();
    for pid in rules.candidates(item) {
        if let Some(&scale) = solved.allocations.get(&(item, pid.clone()))
            && scale > EPS
        {
            let out_rate = scale * rules.process(pid).net_output_of(item);
            if out_rate > EPS {
                shares.push((pid.clone(), out_rate, scale));
            }
        }
    }
    for ((alloc_item, pid), &scale) in &solved.allocations {
        if *alloc_item == item && scale > EPS && !shares.iter().any(|(p, _, _)| p == pid) {
            let out_rate = scale * rules.process(pid).net_output_of(item);
            if out_rate > EPS {
                shares.push((pid.clone(), out_rate, scale));
            }
        }
    }
    shares
}

/// 判断该物品是否为无子节点的简单叶节点（单一纯采集、纯外部直供、纯副产抵扣或纯缺口）。
fn is_simple_leaf_shares(
    byp_used: f64,
    ext_sup: f64,
    unmet: f64,
    process_shares: &[(ProcessId, f64, f64)],
    rules: &EffectiveRules,
) -> bool {
    let source_count = usize::from(byp_used > EPS)
        + usize::from(ext_sup > EPS)
        + usize::from(unmet > EPS)
        + process_shares.len();
    if source_count == 0 {
        return true;
    }
    if source_count > 1 {
        return false;
    }
    if process_shares.len() == 1 {
        let pid = &process_shares[0].0;
        let proc_def = rules.process(pid);
        if proc_def.is_composite() {
            return false;
        }
        let has_act = proc_def
            .members
            .iter()
            .any(|&(rid, _)| !CATALOG.recipe(rid).activation_inputs.is_empty());
        proc_def.net_inputs.is_empty() && !has_act
    } else {
        true
    }
}

/// 计算某个物品在稳态解中的总供给规模。
fn item_total_supply(item: ItemId, solved: &SolvedFlows, rules: &EffectiveRules) -> f64 {
    let byp_used = *solved.byproduct_used.get(&item).unwrap_or(&0.0);
    let ext_sup = *solved.external_supply.get(&item).unwrap_or(&0.0);
    let unmet = *solved.unmet_demands.get(&item).unwrap_or(&0.0)
        + solved
            .controlled_shortfalls
            .get(&item)
            .map_or(0.0, |sf| sf.shortfall);
    let proc_sum: f64 = collect_process_shares(item, solved, rules)
        .into_iter()
        .map(|(_, out_rate, _)| out_rate)
        .sum();
    byp_used + ext_sup + unmet + proc_sum
}

/// 在工艺单元层级分析正增益闭环系数、共享中间产物集合及其下游到上游拓扑顺序。
fn analyze_item_graph(solved: &SolvedFlows, rules: &EffectiveRules) -> ItemTreeAnalysis {
    // 1. 构建物品级有向依赖图：item -> 上游依赖物品集合。
    let mut adj: BTreeMap<ItemId, BTreeSet<ItemId>> = BTreeMap::new();
    let mut gross_out: BTreeMap<ItemId, f64> = BTreeMap::new();
    for ((item, pid), &scale) in &solved.allocations {
        if scale <= EPS {
            continue;
        }
        let proc_def = rules.process(pid);
        *gross_out.entry(*item).or_insert(0.0) += scale * proc_def.net_output_of(*item);
        for &(in_item, net_in) in &proc_def.net_inputs {
            if net_in > EPS {
                adj.entry(*item).or_default().insert(in_item);
            }
        }
        for &(rid, _) in &proc_def.members {
            if let Some(acts) = solved.auxiliary.activation_by_recipe.get(&rid) {
                for &(act_item, act_rate) in acts {
                    if act_rate > EPS {
                        adj.entry(*item).or_default().insert(act_item);
                    }
                }
            }
        }
    }

    let can_reach = |from: ItemId, to: ItemId| -> bool {
        let mut visited = BTreeSet::new();
        let mut stack = vec![from];
        while let Some(u) = stack.pop() {
            if let Some(nexts) = adj.get(&u) {
                for &v in nexts {
                    if v == to {
                        return true;
                    }
                    if visited.insert(v) {
                        stack.push(v);
                    }
                }
            }
        }
        false
    };

    // 2. 计算正增益闭环毛/净系数（兼容禁用内置组合后走原子自循环的情形）。
    let mut internal_feedback: BTreeMap<ItemId, f64> = BTreeMap::new();
    for ((consumer_item, pid), &scale) in &solved.allocations {
        if scale <= EPS {
            continue;
        }
        let proc_def = rules.process(pid);
        for &(in_item, net_in) in &proc_def.net_inputs {
            if net_in > EPS && *consumer_item != in_item && can_reach(in_item, *consumer_item) {
                *internal_feedback.entry(in_item).or_insert(0.0) += scale * net_in;
            }
        }
    }

    let mut cycle_ratios = BTreeMap::new();
    for (item, feedback) in internal_feedback {
        if let Some(&gross) = gross_out.get(&item) {
            let net = gross - feedback;
            if net > EPS && gross > net + EPS {
                cycle_ratios.insert(item, gross / net);
            }
        }
    }

    // 3. 按活跃工艺与环境维持统计每个物品的非闭环独立消费者集合与内部消耗速率。
    let mut consumers: BTreeMap<ItemId, BTreeSet<String>> = BTreeMap::new();
    let mut internal_demand_rates: BTreeMap<ItemId, f64> = BTreeMap::new();

    for ((primary_item, pid), &scale) in &solved.allocations {
        if scale <= EPS {
            continue;
        }
        let proc_def = rules.process(pid);
        let consumer_key = match pid {
            ProcessId::Atomic(rid) => format!("a:{}", rid.as_str()),
            ProcessId::Composite(cid) => format!("c:{cid}"),
        };
        for &(in_item, net_in) in &proc_def.net_inputs {
            if net_in <= EPS {
                continue;
            }
            let is_cycle_feedback = *primary_item != in_item && can_reach(in_item, *primary_item);
            if !is_cycle_feedback {
                consumers
                    .entry(in_item)
                    .or_default()
                    .insert(consumer_key.clone());
                *internal_demand_rates.entry(in_item).or_insert(0.0) += scale * net_in;
            }
        }
        for &(rid, ratio) in &proc_def.members {
            let total_m = *solved.prod_recipe_machines.get(&rid).unwrap_or(&0.0);
            if let Some(acts) = solved.auxiliary.activation_by_recipe.get(&rid) {
                let share = if total_m > EPS {
                    ((scale * ratio) / total_m).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                for &(act_item, total_act_rate) in acts {
                    let act_rate = total_act_rate * share;
                    if act_rate > EPS {
                        consumers
                            .entry(act_item)
                            .or_default()
                            .insert(consumer_key.clone());
                        *internal_demand_rates.entry(act_item).or_insert(0.0) += act_rate;
                    }
                }
            }
        }
    }

    for (&rid, &m) in &solved.auxiliary.maintenance_recipe_machines {
        if m <= EPS {
            continue;
        }
        let r = CATALOG.recipe(rid);
        let consumer_key = format!("m:{}", rid.as_str());
        for input in r.inputs {
            let net_in = r.input_rate_per_min(input.item) - r.output_rate_per_min(input.item);
            if net_in > EPS {
                consumers
                    .entry(input.item)
                    .or_default()
                    .insert(consumer_key.clone());
                *internal_demand_rates.entry(input.item).or_insert(0.0) += m * net_in;
            }
        }
    }

    // 4. 判定需独立成树的共享中间产物集合。
    let mut hoisted_items = BTreeSet::new();
    for &item in ItemId::ALL {
        let byp_used = *solved.byproduct_used.get(&item).unwrap_or(&0.0);
        let ext_sup = *solved.external_supply.get(&item).unwrap_or(&0.0);
        let unmet = *solved.unmet_demands.get(&item).unwrap_or(&0.0)
            + solved
                .controlled_shortfalls
                .get(&item)
                .map_or(0.0, |sf| sf.shortfall);
        let shares = collect_process_shares(item, solved, rules);
        let total_sup =
            byp_used + ext_sup + unmet + shares.iter().map(|(_, out, _)| *out).sum::<f64>();
        if total_sup <= EPS {
            continue;
        }

        let downstream_consumers = consumers.get(&item).map_or(0, BTreeSet::len);
        let has_external_out = solved.target_demands.get(&item).copied().unwrap_or(0.0) > EPS
            || solved.controlled_surplus.get(&item).copied().unwrap_or(0.0) > EPS;
        let total_uses = downstream_consumers + usize::from(has_external_out);

        if is_simple_leaf_shares(byp_used, ext_sup, unmet, &shares, rules) {
            continue;
        }

        let is_controlled_shared =
            solved.production_targets.contains_key(&item) && downstream_consumers > 0;
        if total_uses >= 2 || is_controlled_shared {
            hoisted_items.insert(item);
        }
    }

    // 5. 对共享中间产物按「下游 → 上游」拓扑排序（同层按 ItemId 保证确定性）。
    let mut sub_adj: BTreeMap<ItemId, BTreeSet<ItemId>> = BTreeMap::new();
    let mut indeg: BTreeMap<ItemId, usize> = hoisted_items.iter().map(|&i| (i, 0)).collect();
    for &u in &hoisted_items {
        let mut visited = BTreeSet::new();
        let mut stack: Vec<ItemId> = adj
            .get(&u)
            .into_iter()
            .flat_map(|s| s.iter().copied())
            .collect();
        while let Some(curr) = stack.pop() {
            if curr == u || !visited.insert(curr) {
                continue;
            }
            if hoisted_items.contains(&curr) {
                if !can_reach(curr, u) && sub_adj.entry(u).or_default().insert(curr) {
                    *indeg.entry(curr).or_insert(0) += 1;
                }
            } else if let Some(nexts) = adj.get(&curr) {
                for &nxt in nexts {
                    if !visited.contains(&nxt) {
                        stack.push(nxt);
                    }
                }
            }
        }
    }

    let mut ready: BTreeSet<ItemId> = indeg
        .iter()
        .filter_map(|(&item, &d)| (d == 0).then_some(item))
        .collect();
    let mut hoisted_order = Vec::with_capacity(hoisted_items.len());
    while let Some(u) = ready.pop_first() {
        hoisted_order.push(u);
        if let Some(nexts) = sub_adj.get(&u) {
            for &v in nexts {
                if let Some(d) = indeg.get_mut(&v) {
                    *d = d.saturating_sub(1);
                    if *d == 0 {
                        ready.insert(v);
                    }
                }
            }
        }
    }
    for &item in &hoisted_items {
        if !hoisted_order.contains(&item) {
            hoisted_order.push(item);
        }
    }

    ItemTreeAnalysis {
        cycle_ratios,
        hoisted_items,
        hoisted_order,
        internal_demand_rates,
    }
}

/// 为独立抽取的共享产线根节点生成控产或目标去向备注。
fn build_shared_root_note(
    item: ItemId,
    solved: &SolvedFlows,
    analysis: &ItemTreeAnalysis,
) -> Option<String> {
    if let Some(sf) = solved.controlled_shortfalls.get(&item) {
        return Some(format!(
            "控产 {:.0} / 需求 {:.0}（缺口 {:.0}）",
            sf.controlled_rate, sf.downstream_demand, sf.shortfall
        ));
    }
    let internal = *analysis.internal_demand_rates.get(&item).unwrap_or(&0.0);
    if solved.production_targets.contains_key(&item) {
        let surplus = *solved.controlled_surplus.get(&item).unwrap_or(&0.0);
        return Some(format!("控产 · 内部 {:.0} / 净余 {:.0}", internal, surplus));
    }
    if let Some(&target_rate) = solved.target_demands.get(&item) {
        return Some(format!("内部 {:.0} / 目标 {:.0}", internal, target_rate));
    }
    None
}

/// 若原子配方包含自身返料，生成返料比例备注。
fn self_return_note(recipe: &aic_data::RecipeDef) -> Option<String> {
    for input in recipe.inputs {
        let gross = recipe.input_rate_per_min(input.item);
        let ret = recipe.output_rate_per_min(input.item);
        if gross > EPS && ret > EPS && gross > ret {
            let pct = (ret / gross) * 100.0;
            return Some(format!("含 {:.0}% 自返料", pct));
        }
    }
    None
}
