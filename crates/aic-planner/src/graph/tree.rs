//! 统一多树依赖视图构建器（支持组合配方、闭环折叠与共享中间产物抽取）。

use std::collections::{BTreeMap, BTreeSet};

use aic_data::{BuildingId, CATALOG, ItemId, ItemMatter, RecipeId};
use serde::{Deserialize, Serialize};

use crate::EPS;
use crate::environment::EnvironmentAllocation;
use crate::error::PlanError;
use crate::formation::FormationAllocation;
use crate::request::{EffectiveRules, ProcessId};
use crate::resolver::SolvedFlows;
use crate::workload::RecipeWorkload;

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
    /// 关联物品（环境或阵列维持汇总根节点为 `None`）。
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

impl TreeNode {
    /// 构造无配方建筑明细的物品叶节点或折叠引用节点。
    fn item_leaf(
        kind: TreeNodeKind,
        item: ItemId,
        label: String,
        rate_per_min: f64,
        recipe_name: Option<&str>,
        tag: TreeFoldTag,
        note: Option<&str>,
    ) -> Self {
        Self {
            kind,
            item: Some(item),
            label,
            rate_per_min: Some(rate_per_min),
            matter: Some(CATALOG.item(item).matter()),
            recipe: None,
            recipe_name: recipe_name.map(str::to_string),
            building: None,
            building_name: None,
            workload: None,
            combined_recipes: Vec::new(),
            tag,
            note: note.map(str::to_string),
            children: Vec::new(),
        }
    }
}

/// 构建面向无框线多列依赖树展示的统一多树根节点列表。
///
/// - 顶层目标产物、环境/阵列维持与被多处共用的非叶中间产物统一作为平级根节点输出；
/// - 原子配方与组合配方均作为统一工艺单元直接展开；
/// - 引用共享中间产物处直接折叠为 `(*) 见下`，各共享子树按从下游到上游顺序排在下方。
pub(crate) fn build_tree(
    solved: &SolvedFlows,
    rules: &EffectiveRules,
) -> Result<Vec<TreeNode>, PlanError> {
    let mut builder = TreeBuilder::new(solved, rules);
    builder.build_roots()
}

/// 展开单个工艺节点时的局部上下文。
struct ProcessNodeSpec<'a> {
    kind: TreeNodeKind,
    item: ItemId,
    label: String,
    branch_rate: f64,
    effective_gross_rate: f64,
    cycle_mult: f64,
    pid: &'a ProcessId,
    branch_scale: f64,
}

/// 统一多树构建器，维护递归祖先链与已展开物品集合。
struct TreeBuilder<'a> {
    solved: &'a SolvedFlows,
    rules: &'a EffectiveRules,
    analysis: ItemTreeAnalysis,
    ancestors: Vec<ItemId>,
    expanded_items: BTreeSet<ItemId>,
}

impl<'a> TreeBuilder<'a> {
    fn new(solved: &'a SolvedFlows, rules: &'a EffectiveRules) -> Self {
        let analysis = analyze_item_graph(solved, rules);
        Self {
            solved,
            rules,
            analysis,
            ancestors: Vec::new(),
            expanded_items: BTreeSet::new(),
        }
    }

    fn build_roots(&mut self) -> Result<Vec<TreeNode>, PlanError> {
        let mut roots = Vec::new();
        let mut emitted_roots: BTreeSet<ItemId> = BTreeSet::new();

        for (&item, &rate) in &self.solved.target_demands {
            let root_rate = self
                .solved
                .controlled_surplus
                .get(&item)
                .copied()
                .unwrap_or(rate)
                .max(rate);
            self.ancestors.clear();
            roots.push(self.expand_item(item, root_rate, None, false)?);
            emitted_roots.insert(item);
        }

        // 未被任何下游消费的独立控产物料直接作为顶层树展开。
        for (&item, &surplus) in &self.solved.controlled_surplus {
            if emitted_roots.contains(&item)
                || self.analysis.hoisted_items.contains(&item)
                || surplus <= EPS
            {
                continue;
            }
            self.ancestors.clear();
            roots.push(self.expand_item(item, surplus, Some("[控产]"), false)?);
        }

        // 若存在气体环境激发设备，紧接目标树附加「环境覆盖与维持」，使其引用的共享产物均位于下方。
        if !self.solved.auxiliary.environment.allocations.is_empty() {
            let allocations = &self.solved.auxiliary.environment.allocations;
            roots.push(self.build_environment_subtree(allocations)?);
        }

        // 若存在明晦阵列来源设备，单独附加「阵列来源与维持」树。
        if !self.solved.auxiliary.formation.allocations.is_empty() {
            let allocations = &self.solved.auxiliary.formation.allocations;
            roots.push(self.build_formation_subtree(allocations)?);
        }

        // 共享中间产物独立成树，按从下游到上游的依赖顺序追加在同一多树列表中。
        let hoisted_order = self.analysis.hoisted_order.clone();
        for item in hoisted_order {
            let gross_total = item_total_supply(item, self.solved, self.rules);
            if gross_total <= EPS {
                continue;
            }
            let cycle_mult = *self.analysis.cycle_ratios.get(&item).unwrap_or(&1.0);
            let root_rate = gross_total / cycle_mult;
            self.ancestors.clear();
            let mut node = self.expand_item(item, root_rate, None, true)?;
            let summary_note = build_shared_root_note(item, self.solved, &self.analysis);
            node.note = match (summary_note, node.note) {
                (Some(a), Some(b)) => Some(format!("{a} · {b}")),
                (Some(a), None) => Some(a),
                (None, b) => b,
            };
            roots.push(node);
        }

        Ok(roots)
    }

    /// 组装气体环境激发设备的维持子树。
    fn build_environment_subtree(
        &mut self,
        allocations: &[EnvironmentAllocation],
    ) -> Result<TreeNode, PlanError> {
        let mut env_children = Vec::with_capacity(allocations.len());
        for alloc in allocations {
            let mut input_children = Vec::with_capacity(alloc.maintenance_inputs.len());
            for &(gas_item, gas_rate) in &alloc.maintenance_inputs {
                self.ancestors.clear();
                input_children.push(self.expand_item(gas_item, gas_rate, None, false)?);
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
        Ok(TreeNode {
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
        })
    }

    /// 组装明晦阵列来源设备（明晦炉）的维持子树。
    fn build_formation_subtree(
        &mut self,
        allocations: &[FormationAllocation],
    ) -> Result<TreeNode, PlanError> {
        let mut formation_children = Vec::with_capacity(allocations.len());
        for alloc in allocations {
            let mut input_children = Vec::with_capacity(alloc.maintenance_inputs.len());
            for &(input_item, input_rate) in &alloc.maintenance_inputs {
                self.ancestors.clear();
                input_children.push(self.expand_item(input_item, input_rate, None, false)?);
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
        Ok(TreeNode {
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
        })
    }

    /// 递归展开单个物品分支，按该物品在全局解中的供给构成（副产抵扣 + 各顺位工艺 + 外部/缺口）等比分摊。
    fn expand_item(
        &mut self,
        item: ItemId,
        branch_rate: f64,
        prefix_label: Option<&str>,
        is_hoisted_root: bool,
    ) -> Result<TreeNode, PlanError> {
        let item_def = CATALOG.item(item);
        let label = match prefix_label {
            Some(prefix) => format!("{prefix} {}", item_def.name),
            None => item_def.name.to_string(),
        };

        // 1. 环路检测：若该物品已在当前递归祖先链上，立即折叠。
        if self.ancestors.contains(&item) {
            return Ok(TreeNode::item_leaf(
                TreeNodeKind::Item,
                item,
                label,
                branch_rate,
                None,
                TreeFoldTag::CycleRef,
                Some("闭环回流"),
            ));
        }

        // 2. 独立抽取的共享中间产物：引用处直接折叠指向下方独立树。
        if !is_hoisted_root && self.analysis.hoisted_items.contains(&item) {
            return Ok(TreeNode::item_leaf(
                TreeNodeKind::Item,
                item,
                label,
                branch_rate,
                None,
                TreeFoldTag::SharedRef,
                Some("见下"),
            ));
        }

        // 3. 收集该物品在全局解中的所有供给份额。
        let byp_used = *self.solved.byproduct_used.get(&item).unwrap_or(&0.0);
        let ext_sup = *self.solved.external_supply.get(&item).unwrap_or(&0.0);
        let unmet = *self.solved.unmet_demands.get(&item).unwrap_or(&0.0)
            + self
                .solved
                .controlled_shortfalls
                .get(&item)
                .map_or(0.0, |sf| sf.shortfall);

        let process_shares = collect_process_shares(item, self.solved, self.rules);
        let total_supply =
            byp_used + ext_sup + unmet + process_shares.iter().map(|(_, r, _)| *r).sum::<f64>();

        let cycle_mult = *self.analysis.cycle_ratios.get(&item).unwrap_or(&1.0);
        let effective_gross_rate = branch_rate * cycle_mult;
        let is_simple_leaf =
            is_simple_leaf_shares(byp_used, ext_sup, unmet, &process_shares, self.rules);

        // 4. 兜底折叠：未被抽取但已在其他位置展开的非叶节点，仍折叠避免重复展开。
        if !is_simple_leaf && !is_hoisted_root && self.expanded_items.contains(&item) {
            return Ok(TreeNode::item_leaf(
                TreeNodeKind::Item,
                item,
                label,
                branch_rate,
                None,
                TreeFoldTag::SharedRef,
                Some("见上"),
            ));
        }

        if !is_simple_leaf {
            self.expanded_items.insert(item);
        }

        // 5. 单一来源情形：直接扁平挂在当前物品行上。
        let source_count = usize::from(byp_used > EPS)
            + usize::from(ext_sup > EPS)
            + usize::from(unmet > EPS)
            + process_shares.len();

        if source_count == 0 || (source_count == 1 && (ext_sup > EPS || unmet > EPS)) {
            let is_ext = ext_sup > EPS;
            return Ok(TreeNode::item_leaf(
                TreeNodeKind::ExternalOrUnmet,
                item,
                label,
                branch_rate,
                Some(if is_ext {
                    "外部直供"
                } else {
                    "供给缺口"
                }),
                if is_ext {
                    TreeFoldTag::None
                } else {
                    TreeFoldTag::Unmet
                },
                None,
            ));
        }

        if source_count == 1 && byp_used > EPS {
            return Ok(TreeNode::item_leaf(
                TreeNodeKind::ByproductCredit,
                item,
                label,
                branch_rate,
                Some("副产物抵扣"),
                TreeFoldTag::None,
                None,
            ));
        }

        if source_count == 1 && process_shares.len() == 1 {
            let (pid, total_out, total_scale) = &process_shares[0];
            let ratio = if *total_out > EPS {
                effective_gross_rate / *total_out
            } else {
                0.0
            };
            return self.build_process_node(ProcessNodeSpec {
                kind: TreeNodeKind::Item,
                item,
                label,
                branch_rate,
                effective_gross_rate,
                cycle_mult,
                pid,
                branch_scale: *total_scale * ratio,
            });
        }

        // 6. 多来源拆分情形。
        let ratio = if total_supply > EPS {
            effective_gross_rate / total_supply
        } else {
            0.0
        };
        let mut children = Vec::new();
        self.ancestors.push(item);

        if byp_used > EPS {
            children.push(TreeNode::item_leaf(
                TreeNodeKind::ByproductCredit,
                item,
                format!("{} [副产抵扣]", item_def.name),
                byp_used * ratio,
                Some("副产物抵扣"),
                TreeFoldTag::None,
                None,
            ));
        }

        for (pid, out_rate, total_scale) in &process_shares {
            let proc_def = self.rules.process(pid);
            let sub_rate = *out_rate * ratio;
            children.push(self.build_process_node(ProcessNodeSpec {
                kind: TreeNodeKind::RecipeBranch,
                item,
                label: format!("路线：{}", proc_def.name),
                branch_rate: sub_rate,
                effective_gross_rate: sub_rate,
                cycle_mult: 1.0,
                pid,
                branch_scale: *total_scale * ratio,
            })?);
        }

        if ext_sup > EPS {
            children.push(TreeNode::item_leaf(
                TreeNodeKind::ExternalOrUnmet,
                item,
                format!("{} [外部直供]", item_def.name),
                ext_sup * ratio,
                Some("外部直供"),
                TreeFoldTag::None,
                None,
            ));
        }

        if unmet > EPS {
            let is_ctrl_shortfall = self.solved.controlled_shortfalls.contains_key(&item);
            children.push(TreeNode::item_leaf(
                TreeNodeKind::ExternalOrUnmet,
                item,
                format!("{} [缺口]", item_def.name),
                unmet * ratio,
                Some(if is_ctrl_shortfall {
                    "控产缺口"
                } else {
                    "供给缺口"
                }),
                TreeFoldTag::Unmet,
                Some(if is_ctrl_shortfall {
                    "低于控产设定"
                } else {
                    "需副产或外部补足"
                }),
            ));
        }

        self.ancestors.pop();

        let mut parent = TreeNode::item_leaf(
            TreeNodeKind::Item,
            item,
            label,
            branch_rate,
            Some("多路线合并"),
            TreeFoldTag::None,
            None,
        );
        parent.children = children;
        Ok(parent)
    }

    /// 将单个工艺单元（原子配方或组合配方）展开为树节点。
    fn build_process_node(&mut self, spec: ProcessNodeSpec<'_>) -> Result<TreeNode, PlanError> {
        let item_def = CATALOG.item(spec.item);
        let proc_def = self.rules.process(spec.pid);

        let push_self = spec.kind == TreeNodeKind::Item;
        if push_self {
            self.ancestors.push(spec.item);
        }
        let children = self.expand_process_inputs(spec.pid, spec.branch_scale)?;
        if push_self {
            self.ancestors.pop();
        }

        let trunc = self
            .solved
            .truncations
            .iter()
            .find(|t| t.item == spec.item && t.process == *spec.pid);

        let (recipe, building, building_name, workload, combined_recipes, self_ret_note) =
            match spec.pid {
                ProcessId::Atomic(rid) => {
                    let r = CATALOG.recipe(*rid);
                    let b = r.default_building();
                    (
                        Some(*rid),
                        Some(b),
                        Some(CATALOG.building(b).name.to_string()),
                        Some(RecipeWorkload::from_recipe(r, spec.branch_scale)?),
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
                            workload: RecipeWorkload::from_recipe(r, spec.branch_scale * ratio)?,
                        });
                    }
                    (None, None, None, None, parts, None)
                }
            };

        let note = if let Some(t) = trunc {
            let limits = t
                .capped_buildings
                .iter()
                .map(|&(b, lim)| format!("{} {} 台", CATALOG.building(b).name, lim))
                .collect::<Vec<_>>()
                .join("、");
            Some(format!("上限 {limits} 截断"))
        } else if spec.cycle_mult > 1.0 + 1e-4 {
            Some(format!("闭环毛产 {:.0}/min", spec.effective_gross_rate))
        } else {
            self_ret_note
        };

        Ok(TreeNode {
            kind: spec.kind,
            item: Some(spec.item),
            label: spec.label,
            rate_per_min: Some(spec.branch_rate),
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
    fn expand_process_inputs(
        &mut self,
        pid: &ProcessId,
        branch_scale: f64,
    ) -> Result<Vec<TreeNode>, PlanError> {
        let proc_def = self.rules.process(pid);
        let mut children = Vec::new();

        for &(in_item, net_in) in &proc_def.net_inputs {
            if net_in > EPS {
                children.push(self.expand_item(in_item, branch_scale * net_in, None, false)?);
            }
        }

        // 合并各成员原子配方按本分支台数占比分摊的独立激活消耗。
        let mut act_order: Vec<ItemId> = Vec::new();
        let mut act_totals: BTreeMap<ItemId, f64> = BTreeMap::new();
        for &(rid, ratio) in &proc_def.members {
            let branch_m = branch_scale * ratio;
            let total_m = *self.solved.prod_recipe_machines.get(&rid).unwrap_or(&0.0);
            if let Some(acts) = self.solved.auxiliary.activation_by_recipe.get(&rid) {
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
            let mut node = self.expand_item(act_item, act_rate, Some("[激活]"), false)?;
            node.kind = TreeNodeKind::ActivationInput;
            children.push(node);
        }

        Ok(children)
    }
}

/// 依赖树中独立消费者的强类型键（区分生产工艺与维持配方）。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum ConsumerKey {
    /// 生产侧工艺单元（原子或组合配方）。
    Process(ProcessId),
    /// 环境或阵列来源维持配方。
    Maintenance(RecipeId),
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

    // 3. 按活跃工艺与维持配方统计每个物品的非闭环独立消费者集合与内部消耗速率。
    let mut consumers: BTreeMap<ItemId, BTreeSet<ConsumerKey>> = BTreeMap::new();
    let mut internal_demand_rates: BTreeMap<ItemId, f64> = BTreeMap::new();

    for ((primary_item, pid), &scale) in &solved.allocations {
        if scale <= EPS {
            continue;
        }
        let proc_def = rules.process(pid);
        let consumer_key = ConsumerKey::Process(pid.clone());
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
        let consumer_key = ConsumerKey::Maintenance(rid);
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
    let hoisted_order = sort_hoisted_items(&hoisted_items, &adj, &can_reach);

    ItemTreeAnalysis {
        cycle_ratios,
        hoisted_items,
        hoisted_order,
        internal_demand_rates,
    }
}

/// 对共享中间产物按「下游 → 上游」依赖拓扑排序，同层按 `ItemId` 保持确定性。
fn sort_hoisted_items(
    hoisted_items: &BTreeSet<ItemId>,
    adj: &BTreeMap<ItemId, BTreeSet<ItemId>>,
    can_reach: &impl Fn(ItemId, ItemId) -> bool,
) -> Vec<ItemId> {
    let mut sub_adj: BTreeMap<ItemId, BTreeSet<ItemId>> = BTreeMap::new();
    let mut indeg: BTreeMap<ItemId, usize> = hoisted_items.iter().map(|&i| (i, 0)).collect();
    for &u in hoisted_items {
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
    for &item in hoisted_items {
        if !hoisted_order.contains(&item) {
            hoisted_order.push(item);
        }
    }
    hoisted_order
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
