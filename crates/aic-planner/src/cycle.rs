//! 循环依赖检测（自研轻量 DFS）与闭环诊断辅助。
//!
//! 用于：
//! 1. 在迭代求解未收敛时，定位并格式化精确的循环依赖链（供报错诊断）；
//! 2. 识别稳态解中客观存在的合法正增益闭环（如砂叶↔砂叶种子、锦草↔锦草种子、
//!    惰性壤晶废液↔提纯机回流），供依赖图与树形展示标注。

use std::collections::{BTreeMap, BTreeSet};

use aic_data::{CATALOG, ItemId, RecipeId};

/// 容差阈值。
const EPS: f64 = 1e-9;

/// 在当前活跃配方分配图上执行 DFS，查找并格式化第一条环路描述（用于未收敛错误诊断）。
pub(crate) fn describe_active_cycle(
    alloc: &BTreeMap<(ItemId, RecipeId), f64>,
) -> Option<String> {
    // 构建有向邻接表：物品 -> [(选用配方, 净依赖上游物品)]
    let mut adj: BTreeMap<ItemId, Vec<(RecipeId, ItemId)>> = BTreeMap::new();
    for (&(item, rid), &machines) in alloc {
        if machines <= EPS {
            continue;
        }
        let recipe = CATALOG.recipe(rid);
        for input in recipe.inputs {
            let net_in = recipe.input_rate_per_min(input.item) - recipe.output_rate_per_min(input.item);
            if net_in > EPS {
                adj.entry(item).or_default().push((rid, input.item));
            }
        }
        for act in recipe.activation_inputs {
            if act.per_min > EPS {
                adj.entry(item).or_default().push((rid, act.item));
            }
        }
    }

    let mut state: BTreeMap<ItemId, u8> = BTreeMap::new(); // 0=未访问, 1=栈中, 2=已完成
    let mut stack: Vec<(ItemId, Option<RecipeId>)> = Vec::new();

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
    adj: &BTreeMap<ItemId, Vec<(RecipeId, ItemId)>>,
    state: &mut BTreeMap<ItemId, u8>,
    stack: &mut Vec<(ItemId, Option<RecipeId>)>,
) -> Option<String> {
    state.insert(u, 1);
    if let Some(neighbors) = adj.get(&u) {
        for &(rid, v) in neighbors {
            stack.push((u, Some(rid)));
            match *state.get(&v).unwrap_or(&0) {
                0 => {
                    if let Some(found) = dfs_cycle(v, adj, state, stack) {
                        return Some(found);
                    }
                }
                1 => {
                    // 回溯提取环路片段并转为可读中文链路。
                    if let Some(pos) = stack.iter().position(|(item, _)| *item == v) {
                        let mut parts = Vec::new();
                        for &(item, r_opt) in &stack[pos..] {
                            let item_name = CATALOG.item(item).name;
                            if let Some(r) = r_opt {
                                parts.push(format!("{item_name} ─[{}]→", CATALOG.recipe(r).name));
                            }
                        }
                        parts.push(CATALOG.item(v).name.to_string());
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

/// 收集在稳态活跃分配中参与了环路（如种植↔采种循环）的物品集合。
#[allow(dead_code)]
pub(crate) fn collect_cycle_items(alloc: &BTreeMap<(ItemId, RecipeId), f64>) -> BTreeSet<ItemId> {
    let mut adj: BTreeMap<ItemId, BTreeSet<ItemId>> = BTreeMap::new();
    for (&(item, rid), &machines) in alloc {
        if machines <= EPS {
            continue;
        }
        let recipe = CATALOG.recipe(rid);
        for input in recipe.inputs {
            let net_in = recipe.input_rate_per_min(input.item) - recipe.output_rate_per_min(input.item);
            if net_in > EPS {
                adj.entry(item).or_default().insert(input.item);
            }
        }
    }

    // 对每个活跃物品做可达性检查：若能沿有向边回到自身，则属于环路成员。
    let mut in_cycle = BTreeSet::new();
    for &start in adj.keys() {
        let mut visited = BTreeSet::new();
        let mut queue = Vec::new();
        if let Some(first_hop) = adj.get(&start) {
            for &next in first_hop {
                if next == start {
                    in_cycle.insert(start);
                    break;
                }
                if visited.insert(next) {
                    queue.push(next);
                }
            }
        }
        while let Some(curr) = queue.pop() {
            if curr == start {
                in_cycle.insert(start);
                break;
            }
            if let Some(nexts) = adj.get(&curr) {
                for &n in nexts {
                    if n == start {
                        in_cycle.insert(start);
                        queue.clear();
                        break;
                    }
                    if visited.insert(n) {
                        queue.push(n);
                    }
                }
            }
        }
    }
    in_cycle
}
