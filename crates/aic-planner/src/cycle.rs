//! 循环依赖检测（DFS）与闭环诊断辅助。

use std::collections::BTreeMap;

use aic_data::{CATALOG, ItemId};

use crate::EPS;
use crate::request::{EffectiveRules, ProcessId};

/// DFS 遍历节点访问状态。
#[derive(Clone, Copy, PartialEq, Eq)]
enum VisitState {
    /// 尚未访问。
    Unvisited,
    /// 位于当前递归栈中。
    Visiting,
    /// 已完成完整探索。
    Visited,
}

/// 在当前活跃工艺分配图上执行 DFS，查找并格式化第一条环路描述。
pub(crate) fn describe_active_cycle(
    alloc: &BTreeMap<(ItemId, ProcessId), f64>,
    rules: &EffectiveRules,
) -> Option<String> {
    let mut adj: BTreeMap<ItemId, Vec<(String, ItemId)>> = BTreeMap::new();
    for ((item, pid), &scale) in alloc {
        if scale <= EPS {
            continue;
        }
        let proc_def = rules.process(pid);
        for &(in_item, net_in) in &proc_def.net_inputs {
            if net_in > EPS {
                adj.entry(*item)
                    .or_default()
                    .push((proc_def.name.clone(), in_item));
            }
        }
        for &(rid, _) in &proc_def.members {
            for act in CATALOG.recipe(rid).activation_inputs {
                if act.per_min > EPS {
                    adj.entry(*item)
                        .or_default()
                        .push((proc_def.name.clone(), act.item));
                }
            }
        }
    }

    let mut state: BTreeMap<ItemId, VisitState> = BTreeMap::new();
    let mut stack: Vec<(ItemId, Option<String>)> = Vec::new();

    for &start in adj.keys() {
        if state.get(&start).copied().unwrap_or(VisitState::Unvisited) != VisitState::Unvisited {
            continue;
        }
        if let Some(cycle_str) = dfs_cycle(start, &adj, &mut state, &mut stack) {
            return Some(cycle_str);
        }
    }
    None
}

fn dfs_cycle(
    u: ItemId,
    adj: &BTreeMap<ItemId, Vec<(String, ItemId)>>,
    state: &mut BTreeMap<ItemId, VisitState>,
    stack: &mut Vec<(ItemId, Option<String>)>,
) -> Option<String> {
    state.insert(u, VisitState::Visiting);
    if let Some(neighbors) = adj.get(&u) {
        for (proc_name, v) in neighbors {
            stack.push((u, Some(proc_name.clone())));
            match state.get(v).copied().unwrap_or(VisitState::Unvisited) {
                VisitState::Unvisited => {
                    if let Some(found) = dfs_cycle(*v, adj, state, stack) {
                        return Some(found);
                    }
                }
                VisitState::Visiting => {
                    if let Some(pos) = stack.iter().position(|(item, _)| *item == *v) {
                        let mut parts = Vec::new();
                        for (item, name_opt) in &stack[pos..] {
                            let item_name = CATALOG.item(*item).name;
                            if let Some(name) = name_opt {
                                parts.push(format!("{item_name} ─[{name}]→"));
                            }
                        }
                        parts.push(CATALOG.item(*v).name.to_string());
                        return Some(parts.join(" "));
                    }
                }
                VisitState::Visited => {}
            }
            stack.pop();
        }
    }
    state.insert(u, VisitState::Visited);
    None
}
