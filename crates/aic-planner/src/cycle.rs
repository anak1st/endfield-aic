//! 循环依赖检测（DFS）与闭环诊断辅助。

use std::collections::BTreeMap;

use aic_data::{CATALOG, ItemId};

use crate::request::{EffectiveRules, ProcessId};

const EPS: f64 = 1e-9;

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

    let mut state: BTreeMap<ItemId, u8> = BTreeMap::new();
    let mut stack: Vec<(ItemId, Option<String>)> = Vec::new();

    for &start in adj.keys() {
        if *state.get(&start).unwrap_or(&0) != 0 {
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
    state: &mut BTreeMap<ItemId, u8>,
    stack: &mut Vec<(ItemId, Option<String>)>,
) -> Option<String> {
    state.insert(u, 1);
    if let Some(neighbors) = adj.get(&u) {
        for (proc_name, v) in neighbors {
            stack.push((u, Some(proc_name.clone())));
            match *state.get(v).unwrap_or(&0) {
                0 => {
                    if let Some(found) = dfs_cycle(*v, adj, state, stack) {
                        return Some(found);
                    }
                }
                1 => {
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
                _ => {}
            }
            stack.pop();
        }
    }
    state.insert(u, 2);
    None
}
