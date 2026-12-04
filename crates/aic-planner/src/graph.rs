//! 轻量依赖图与树形展示视图构建器（零 `petgraph` 依赖）。
//!
//! 职责：
//! 1. 将稳态流量解整理为紧凑的 `DependencyGraph`（节点、有向流量边、Kahn 拓扑分层）；
//! 2. 生成面向终端多列依赖树与交互 TUI 的 `TreeNode` 层次结构，自动对多分支共享节点
//!    与正增益回流环路打上 `(*)` / `(↻)` 折叠标记，防止树展开爆炸或死循环。

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use aic_data::{BuildingId, CATALOG, ItemId, ItemMatter, RecipeId, RecipeKind};
use serde::{Deserialize, Serialize};

use crate::environment::safe_ceil;
use crate::request::EffectiveRules;
use crate::resolver::SolvedFlows;

const EPS: f64 = 1e-9;

/// 依赖图节点类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GraphNodeKind {
    /// 源头资源采集节点（矿机、水泵、气泵）。
    Extraction,
    /// 常规工艺制造或阵列转化节点。
    Crafting,
    /// 环境覆盖设备维持节点（气体散布机、分影明晦炉）。
    EnvironmentMaintenance,
    /// 外部直供或未满足缺口节点。
    ExternalOrUnmet,
}

/// 依赖图中的单个逻辑节点（对应一条活跃配方或外部来源）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphNode {
    /// 节点紧凑整数索引。
    pub id: usize,
    /// 节点唯一文本键（用于 Mermaid / DOT 导出）。
    pub key: String,
    /// 节点中文展示名称。
    pub label: String,
    /// 节点类别。
    pub kind: GraphNodeKind,
    /// 对应配方标识（外部直供节点为 `None`）。
    pub recipe: Option<RecipeId>,
    /// 对应默认执行建筑标识。
    pub building: Option<BuildingId>,
    /// 精确理论运行台数。
    pub machines: f64,
    /// 向上取整后的实际建造台数。
    pub actual_machines: u32,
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
    /// 独立通道固定激活消耗（如固气转化机 `6/min` 息壤气）。
    ActivationInput,
    /// 环境发射设备维持消耗（如惰气、息壤气）。
    EnvironmentMaintenance,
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
    /// 常规物品需求节点（关联单条配方或作为多路线聚合父节点）。
    Item,
    /// 同一物品被拆分为多条配方路线时的单条子路线（例如上限截断回退或副产回收并行）。
    RecipeBranch,
    /// 独立激活消耗子节点（如 `固气转化机` 的 `6/min` 息壤气）。
    ActivationInput,
    /// 环境发射设备维持节点（如气体散布机、分影明晦炉）。
    EnvironmentEmitter,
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
    /// 该中间产物已在上方展开过，此处折叠引用 `(*)`。
    SharedRef,
    /// 命中正增益或回流闭环，停止递归展开 `(↻)`。
    CycleRef,
    /// 触碰地区建筑上限并已截断回退至下一顺位 `[触顶]`。
    Capped,
    /// 该物品未能被可用配方或副产完全满足 `[缺口]`。
    Unmet,
}

/// 面向无框线多列依赖树渲染的树节点。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TreeNode {
    /// 节点类别。
    pub kind: TreeNodeKind,
    /// 关联物品（环境维持汇总根节点为 `None`）。
    pub item: Option<ItemId>,
    /// 节点左侧展示标题（如 `高容武陵电池`、`息壤`、`[激活] 息壤气`）。
    pub label: String,
    /// 当前分支分摊速率（个/分钟；无明确单一物品速率时为 `None`）。
    pub rate_per_min: Option<f64>,
    /// 物品形态（用于折算传送带 30/min 或管道 120/min）。
    pub matter: Option<ItemMatter>,
    /// 关联配方标识。
    pub recipe: Option<RecipeId>,
    /// 配方中文名。
    pub recipe_name: Option<String>,
    /// 关联建筑标识。
    pub building: Option<BuildingId>,
    /// 建筑中文名。
    pub building_name: Option<String>,
    /// 本分支分摊的理论设备台数。
    pub machines: Option<f64>,
    /// 本节点附带的折叠/状态标记。
    pub tag: TreeFoldTag,
    /// 可选补充备注（如 `返料 20%`、`上限 16 台`）。
    pub note: Option<String>,
    /// 子依赖节点列表。
    pub children: Vec<TreeNode>,
}

/// 根据稳态解构建完整依赖图（含 Kahn 拓扑分层）。
pub(crate) fn build_graph(solved: &SolvedFlows) -> DependencyGraph {
    let mut nodes: Vec<GraphNode> = Vec::new();
    let mut recipe_to_node: BTreeMap<RecipeId, usize> = BTreeMap::new();
    let mut external_to_node: BTreeMap<ItemId, usize> = BTreeMap::new();

    // 1. 注册所有活跃配方节点（生产 + 环境维持）。
    for (&rid, &machines) in &solved.recipe_machines {
        if machines <= EPS {
            continue;
        }
        let recipe = CATALOG.recipe(rid);
        let building = recipe.default_building();
        let kind = match recipe.kind {
            RecipeKind::Extraction => GraphNodeKind::Extraction,
            RecipeKind::EnvironmentMaintenance => GraphNodeKind::EnvironmentMaintenance,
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
            machines,
            actual_machines: safe_ceil(machines),
            topo_layer: 0,
        });
        recipe_to_node.insert(rid, id);
    }

    // 2. 注册外部直供或未满足缺口源节点。
    let mut special_sources: BTreeSet<ItemId> = solved.external_supply.keys().copied().collect();
    special_sources.extend(solved.unmet_demands.keys().copied());
    for item in special_sources {
        let is_ext = solved.external_supply.contains_key(&item);
        let id = nodes.len();
        let tag = if is_ext { "外部直供" } else { "供给缺口" };
        nodes.push(GraphNode {
            id,
            key: format!("ext_{}", item.as_str()),
            label: format!("{} [{}]", CATALOG.item(item).name, tag),
            kind: GraphNodeKind::ExternalOrUnmet,
            recipe: None,
            building: None,
            machines: 0.0,
            actual_machines: 0,
            topo_layer: 0,
        });
        external_to_node.insert(item, id);
    }

    // 3. 统计每种物品的各个供给节点及其总产出量，用于按比例连边。
    //    suppliers[item] = [(node_id, output_rate, is_byproduct)]
    let mut suppliers: BTreeMap<ItemId, Vec<(usize, f64, bool)>> = BTreeMap::new();
    for (&(primary_item, rid), &machines) in &solved.allocations {
        if machines <= EPS {
            continue;
        }
        let Some(&node_id) = recipe_to_node.get(&rid) else {
            continue;
        };
        let recipe = CATALOG.recipe(rid);
        for out in recipe.outputs {
            let net_out = recipe.output_rate_per_min(out.item) - recipe.input_rate_per_min(out.item);
            if net_out > EPS {
                suppliers.entry(out.item).or_default().push((
                    node_id,
                    machines * net_out,
                    out.item != primary_item,
                ));
            }
        }
    }
    for (&item, &rate) in &solved.external_supply {
        if rate > EPS
            && let Some(&node_id) = external_to_node.get(&item)
        {
            suppliers.entry(item).or_default().push((node_id, rate, false));
        }
    }
    for (&item, &rate) in &solved.unmet_demands {
        if rate > EPS
            && let Some(&node_id) = external_to_node.get(&item)
        {
            suppliers.entry(item).or_default().push((node_id, rate, false));
        }
    }

    // 4. 构建有向边：对每个消费节点的工艺输入、激活输入和环境维持输入，按供给占比连边。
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
        let base_kind = if recipe.kind == RecipeKind::EnvironmentMaintenance {
            GraphEdgeKind::EnvironmentMaintenance
        } else {
            GraphEdgeKind::CraftInput
        };
        for input in recipe.inputs {
            let net_in = recipe.input_rate_per_min(input.item) - recipe.output_rate_per_min(input.item);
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

    // 5. Kahn 拓扑分层（若存在正增益环路，将剩余环内节点统一归入下一层并保持确定性顺序）。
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

    DependencyGraph {
        nodes,
        edges,
        topo_layers,
    }
}

/// 构建面向无框线多列依赖树展示的树节点列表。
///
/// - 每个用户目标产物生成一棵主依赖树；
/// - 若产线启用了环境覆盖设备（如气体散布机、分影明晦炉），额外附加一棵「环境维持」子树；
/// - 同一中间产物在多条支路中被共享时，首次展开完整子树，后续引用自动标记 `(*)` 折叠。
pub(crate) fn build_tree(solved: &SolvedFlows, rules: &EffectiveRules) -> Vec<TreeNode> {
    let cycle_ratios = compute_cycle_gross_multipliers(solved);
    let mut expanded_items: BTreeSet<ItemId> = BTreeSet::new();
    let mut roots = Vec::new();

    for (&item, &rate) in &solved.target_demands {
        let mut ancestors = Vec::new();
        roots.push(expand_item_node(
            item,
            rate,
            solved,
            rules,
            &cycle_ratios,
            &mut ancestors,
            &mut expanded_items,
            None,
        ));
    }

    // 若存在环境发射设备，附加「环境维持」根节点，确保 100% 消耗的气体都在树中可见。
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
                    &cycle_ratios,
                    &mut ancestors,
                    &mut expanded_items,
                    None,
                ));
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
                machines: Some(f64::from(alloc.emitter_count)),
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
            machines: None,
            tag: TreeFoldTag::None,
            note: None,
            children: env_children,
        });
    }

    roots
}

/// 递归展开单个物品分支，按该物品在全局解中的供给构成（副产抵扣 + 各顺位配方 + 外部/缺口）等比分摊。
#[allow(clippy::too_many_arguments)]
fn expand_item_node(
    item: ItemId,
    branch_rate: f64,
    solved: &SolvedFlows,
    rules: &EffectiveRules,
    cycle_ratios: &BTreeMap<ItemId, f64>,
    ancestors: &mut Vec<ItemId>,
    expanded_items: &mut BTreeSet<ItemId>,
    prefix_label: Option<&str>,
) -> TreeNode {
    let item_def = CATALOG.item(item);
    let label = match prefix_label {
        Some(prefix) => format!("{prefix} {}", item_def.name),
        None => item_def.name.to_string(),
    };

    // 1. 环路检测：若该物品已在当前递归祖先链上（如砂叶 → 砂叶种子 → 砂叶），立即折叠。
    if ancestors.contains(&item) {
        return TreeNode {
            kind: TreeNodeKind::Item,
            item: Some(item),
            label,
            rate_per_min: Some(branch_rate),
            matter: Some(item_def.matter),
            recipe: None,
            recipe_name: None,
            building: None,
            building_name: None,
            machines: None,
            tag: TreeFoldTag::CycleRef,
            note: Some("闭环回流".to_string()),
            children: Vec::new(),
        };
    }

    // 2. 收集该物品在全局解中的所有供给份额。
    let byp_used = *solved.byproduct_used.get(&item).unwrap_or(&0.0);
    let ext_sup = *solved.external_supply.get(&item).unwrap_or(&0.0);
    let unmet = *solved.unmet_demands.get(&item).unwrap_or(&0.0);

    // 按候选优先级顺序收集分配给该物品的配方。
    let mut recipe_shares: Vec<(RecipeId, f64, f64)> = Vec::new(); // (rid, total_out_rate, total_machines)
    for &rid in rules.candidates(item) {
        if let Some(&m) = solved.allocations.get(&(item, rid))
            && m > EPS
        {
            let r = CATALOG.recipe(rid);
            let out_rate = m * (r.output_rate_per_min(item) - r.input_rate_per_min(item));
            if out_rate > EPS {
                recipe_shares.push((rid, out_rate, m));
            }
        }
    }
    // 兜底补充可能未在候选链出现但存在于 allocations 中的配方。
    for (&(alloc_item, rid), &m) in &solved.allocations {
        if alloc_item == item
            && m > EPS
            && !recipe_shares.iter().any(|(r, _, _)| *r == rid)
        {
            let r = CATALOG.recipe(rid);
            let out_rate = m * (r.output_rate_per_min(item) - r.input_rate_per_min(item));
            if out_rate > EPS {
                recipe_shares.push((rid, out_rate, m));
            }
        }
    }

    let total_supply = byp_used
        + ext_sup
        + unmet
        + recipe_shares.iter().map(|(_, r, _)| *r).sum::<f64>();

    // 若该物品为正增益循环入口（例如砂叶↔砂叶种子、锦草↔锦草种子），
    // 父节点传入的 `branch_rate` 为“净外供需求”，此处乘以 `gross / net` 放大系数
    // 以便树上展示的种植机/采种机台数与闭环毛产量严格自洽。
    let cycle_mult = *cycle_ratios.get(&item).unwrap_or(&1.0);
    let effective_gross_rate = branch_rate * cycle_mult;

    // 判断是否为最底层无子节点的叶子（外部直供、纯采集、纯副产抵扣、纯缺口）。
    let is_single_extraction = recipe_shares.len() == 1
        && byp_used <= EPS
        && ext_sup <= EPS
        && unmet <= EPS
        && CATALOG.recipe(recipe_shares[0].0).inputs.is_empty()
        && CATALOG.recipe(recipe_shares[0].0).activation_inputs.is_empty();

    // 3. 共享节点折叠：非纯叶子且已在树中别处展开过，则折叠为 `(*)`，展示本分支分摊速率与配方概要。
    if !is_single_extraction && expanded_items.contains(&item) {
        let (recipe, recipe_name, building, building_name, machines) =
            if recipe_shares.len() == 1 && total_supply > EPS {
                let (rid, _, total_m) = recipe_shares[0];
                let r = CATALOG.recipe(rid);
                let b = r.default_building();
                (
                    Some(rid),
                    Some(r.name.to_string()),
                    Some(b),
                    Some(CATALOG.building(b).name.to_string()),
                    Some(total_m * (effective_gross_rate / total_supply)),
                )
            } else {
                (None, None, None, None, None)
            };

        return TreeNode {
            kind: TreeNodeKind::Item,
            item: Some(item),
            label,
            rate_per_min: Some(branch_rate),
            matter: Some(item_def.matter),
            recipe,
            recipe_name,
            building,
            building_name,
            machines,
            tag: TreeFoldTag::SharedRef,
            note: Some("见上方展开".to_string()),
            children: Vec::new(),
        };
    }

    if !is_single_extraction {
        expanded_items.insert(item);
    }

    // 4. 单一来源情形：直接扁平挂在当前物品行上，避免多余嵌套。
    let source_count = usize::from(byp_used > EPS)
        + usize::from(ext_sup > EPS)
        + usize::from(unmet > EPS)
        + recipe_shares.len();

    if source_count == 0 || (source_count == 1 && (ext_sup > EPS || unmet > EPS)) {
        let is_ext = ext_sup > EPS;
        return TreeNode {
            kind: TreeNodeKind::ExternalOrUnmet,
            item: Some(item),
            label,
            rate_per_min: Some(branch_rate),
            matter: Some(item_def.matter),
            recipe: None,
            recipe_name: Some(if is_ext { "外部直供" } else { "供给缺口" }.to_string()),
            building: None,
            building_name: None,
            machines: None,
            tag: if is_ext {
                TreeFoldTag::None
            } else {
                TreeFoldTag::Unmet
            },
            note: None,
            children: Vec::new(),
        };
    }

    if source_count == 1 && byp_used > EPS {
        return TreeNode {
            kind: TreeNodeKind::ByproductCredit,
            item: Some(item),
            label,
            rate_per_min: Some(branch_rate),
            matter: Some(item_def.matter),
            recipe: None,
            recipe_name: Some("副产物抵扣".to_string()),
            building: None,
            building_name: None,
            machines: None,
            tag: TreeFoldTag::None,
            note: None,
            children: Vec::new(),
        };
    }

    if source_count == 1 && recipe_shares.len() == 1 {
        let (rid, total_out, total_m) = recipe_shares[0];
        let scale = if total_out > EPS {
            effective_gross_rate / total_out
        } else {
            0.0
        };
        let branch_machines = total_m * scale;
        let r = CATALOG.recipe(rid);
        let b = r.default_building();

        ancestors.push(item);
        let children = expand_recipe_inputs(
            rid,
            branch_machines,
            total_m,
            solved,
            rules,
            cycle_ratios,
            ancestors,
            expanded_items,
        );
        ancestors.pop();

        let note = if cycle_mult > 1.0 + 1e-4 {
            Some(format!("闭环毛产 {:.0}/min", effective_gross_rate))
        } else {
            self_return_note(r)
        };
        let is_capped = solved
            .truncations
            .iter()
            .any(|t| t.item == item && t.recipe == rid);

        return TreeNode {
            kind: TreeNodeKind::Item,
            item: Some(item),
            label,
            rate_per_min: Some(branch_rate),
            matter: Some(item_def.matter),
            recipe: Some(rid),
            recipe_name: Some(r.name.to_string()),
            building: Some(b),
            building_name: Some(CATALOG.building(b).name.to_string()),
            machines: Some(branch_machines),
            tag: if is_capped {
                TreeFoldTag::Capped
            } else {
                TreeFoldTag::None
            },
            note,
            children,
        };
    }

    // 5. 多来源拆分情形（如天有洪炉触顶转固气转化机、或提纯机+反应池并行、或副产+主产并行）。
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
            matter: Some(item_def.matter),
            recipe: None,
            recipe_name: Some("副产物抵扣".to_string()),
            building: None,
            building_name: None,
            machines: None,
            tag: TreeFoldTag::None,
            note: None,
            children: Vec::new(),
        });
    }

    for (rid, out_rate, total_m) in recipe_shares {
        let r = CATALOG.recipe(rid);
        let b = r.default_building();
        let sub_rate = out_rate * ratio;
        let sub_machines = total_m * ratio;
        let sub_children = expand_recipe_inputs(
            rid,
            sub_machines,
            total_m,
            solved,
            rules,
            cycle_ratios,
            ancestors,
            expanded_items,
        );
        let trunc = solved
            .truncations
            .iter()
            .find(|t| t.item == item && t.recipe == rid);
        let note = match (trunc, self_return_note(r)) {
            (Some(t), _) => Some(format!("上限 {} 台截断", t.limit)),
            (None, other) => other,
        };
        children.push(TreeNode {
            kind: TreeNodeKind::RecipeBranch,
            item: Some(item),
            label: format!("路线：{}", r.name),
            rate_per_min: Some(sub_rate),
            matter: Some(item_def.matter),
            recipe: Some(rid),
            recipe_name: Some(r.name.to_string()),
            building: Some(b),
            building_name: Some(CATALOG.building(b).name.to_string()),
            machines: Some(sub_machines),
            tag: if trunc.is_some() {
                TreeFoldTag::Capped
            } else {
                TreeFoldTag::None
            },
            note,
            children: sub_children,
        });
    }

    if ext_sup > EPS {
        children.push(TreeNode {
            kind: TreeNodeKind::ExternalOrUnmet,
            item: Some(item),
            label: format!("{} [外部直供]", item_def.name),
            rate_per_min: Some(ext_sup * ratio),
            matter: Some(item_def.matter),
            recipe: None,
            recipe_name: Some("外部直供".to_string()),
            building: None,
            building_name: None,
            machines: None,
            tag: TreeFoldTag::None,
            note: None,
            children: Vec::new(),
        });
    }

    if unmet > EPS {
        children.push(TreeNode {
            kind: TreeNodeKind::ExternalOrUnmet,
            item: Some(item),
            label: format!("{} [缺口]", item_def.name),
            rate_per_min: Some(unmet * ratio),
            matter: Some(item_def.matter),
            recipe: None,
            recipe_name: Some("供给缺口".to_string()),
            building: None,
            building_name: None,
            machines: None,
            tag: TreeFoldTag::Unmet,
            note: Some("需副产或外部补足".to_string()),
            children: Vec::new(),
        });
    }

    ancestors.pop();

    TreeNode {
        kind: TreeNodeKind::Item,
        item: Some(item),
        label,
        rate_per_min: Some(branch_rate),
        matter: Some(item_def.matter),
        recipe: None,
        recipe_name: Some("多路线合并".to_string()),
        building: None,
        building_name: None,
        machines: None,
        tag: TreeFoldTag::None,
        note: None,
        children,
    }
}

/// 展开某条配方的工艺输入与独立激活输入。
#[allow(clippy::too_many_arguments)]
fn expand_recipe_inputs(
    rid: RecipeId,
    branch_machines: f64,
    total_recipe_machines: f64,
    solved: &SolvedFlows,
    rules: &EffectiveRules,
    cycle_ratios: &BTreeMap<ItemId, f64>,
    ancestors: &mut Vec<ItemId>,
    expanded_items: &mut BTreeSet<ItemId>,
) -> Vec<TreeNode> {
    let recipe = CATALOG.recipe(rid);
    let mut children = Vec::new();

    for input in recipe.inputs {
        let net_in = recipe.input_rate_per_min(input.item) - recipe.output_rate_per_min(input.item);
        if net_in > EPS {
            let need = branch_machines * net_in;
            children.push(expand_item_node(
                input.item,
                need,
                solved,
                rules,
                cycle_ratios,
                ancestors,
                expanded_items,
                None,
            ));
        }
    }

    // 独立激活消耗子节点（按本分支占全局该配方总台数比例分摊展示，确保合计数一致）。
    if let Some(acts) = solved.auxiliary.activation_by_recipe.get(&rid) {
        let share = if total_recipe_machines > EPS {
            (branch_machines / total_recipe_machines).clamp(0.0, 1.0)
        } else {
            1.0
        };
        for &(act_item, total_act_rate) in acts {
            let act_rate = total_act_rate * share;
            if act_rate > EPS {
                let mut node = expand_item_node(
                    act_item,
                    act_rate,
                    solved,
                    rules,
                    cycle_ratios,
                    ancestors,
                    expanded_items,
                    Some("[激活]"),
                );
                node.kind = TreeNodeKind::ActivationInput;
                children.push(node);
            }
        }
    }

    children
}

/// 为正增益闭环中的物品计算「毛产量 / 净外供量」系数（例如砂叶↔砂叶种子为 `2.0`）。
fn compute_cycle_gross_multipliers(solved: &SolvedFlows) -> BTreeMap<ItemId, f64> {
    // 构建活跃物品间有向依赖图：item -> 上游依赖物品集合
    let mut adj: BTreeMap<ItemId, BTreeSet<ItemId>> = BTreeMap::new();
    let mut gross_out: BTreeMap<ItemId, f64> = BTreeMap::new();
    for (&(item, rid), &m) in &solved.allocations {
        if m <= EPS {
            continue;
        }
        let r = CATALOG.recipe(rid);
        let out_rate = m * (r.output_rate_per_min(item) - r.input_rate_per_min(item));
        *gross_out.entry(item).or_insert(0.0) += out_rate;
        for input in r.inputs {
            let net_in = r.input_rate_per_min(input.item) - r.output_rate_per_min(input.item);
            if net_in > EPS {
                adj.entry(item).or_default().insert(input.item);
            }
        }
    }

    // 简易可达性辅助：判断 from 能否沿有向依赖到达 to。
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

    // 统计每个闭环物品被同环内其他节点回流消耗的速率。
    let mut internal_feedback: BTreeMap<ItemId, f64> = BTreeMap::new();
    for (&(consumer_item, rid), &m) in &solved.allocations {
        if m <= EPS {
            continue;
        }
        let r = CATALOG.recipe(rid);
        for input in r.inputs {
            let net_in = r.input_rate_per_min(input.item) - r.output_rate_per_min(input.item);
            if net_in > EPS
                && consumer_item != input.item
                && can_reach(input.item, consumer_item)
            {
                *internal_feedback.entry(input.item).or_insert(0.0) += m * net_in;
            }
        }
    }

    let mut ratios = BTreeMap::new();
    for (item, feedback) in internal_feedback {
        if let Some(&gross) = gross_out.get(&item) {
            let net = gross - feedback;
            if net > EPS && gross > net + EPS {
                ratios.insert(item, gross / net);
            }
        }
    }
    ratios
}

/// 若配方包含自身返料（如 `2阶阵列·衡` 20% 原材料返料），生成简洁备注。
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
