//! 静态游戏数据完整性与不变量自检测试。
//!
//! 在编译测试期拦截：重复注册、遗漏枚举项、端口坐标越界、模式不兼容、
//! 版本排序倒挂、地区基地约束冲突等常见数据录入错误。

use std::collections::HashSet;

use crate::{BuildingId, CATALOG, ItemId, RecipeId, RegionId, WarehouseBusSpec, buildings, recipes};

/// 校验所有 ItemId 枚举项与 ITEM_GROUPS 表一一对应且无重复。
#[test]
fn all_items_exist_uniquely() {
    let all: Vec<_> = CATALOG.items().collect();
    assert_eq!(all.len(), ItemId::COUNT);
    let mut seen = HashSet::new();
    for def in all {
        assert!(seen.insert(def.id), "发现重复注册的物品标识：{:?}", def.id);
        assert!(!def.name.is_empty(), "物品 {:?} 缺少中文名称", def.id);
    }
    for &id in ItemId::ALL {
        assert_eq!(CATALOG.item(id).id, id);
    }
}

/// 校验所有建筑均唯一注册，且端口坐标与端口模式合法。
#[test]
fn all_buildings_exist_with_valid_ports() {
    let all: Vec<_> = CATALOG.buildings().collect();
    assert_eq!(all.len(), BuildingId::COUNT);
    let mut seen = HashSet::new();
    for b in all {
        assert!(seen.insert(b.id), "发现重复注册的建筑标识：{:?}", b.id);
        assert!(b.width > 0 && b.height > 0, "建筑 {:?} 占地尺寸必须大于 0", b.id);
        assert!(!b.modes.is_empty(), "建筑 {:?} 至少需要声明一种运行模式", b.id);
        for port in b.ports {
            assert!(
                port.x < b.width && port.y < b.height,
                "建筑 {:?}（{}×{}）的端口坐标 ({},{}) 越界",
                b.id,
                b.width,
                b.height,
                port.x,
                port.y
            );
            if let Some(m) = port.mode {
                assert!(
                    b.modes.contains(&m),
                    "建筑 {:?} 的端口模式 {:?} 未在设备支持的模式列表中声明",
                    b.id,
                    m
                );
            }
        }
        if let Some(cov) = b.coverage {
            let _ = CATALOG.recipe(cov.maintenance_recipe);
        }
    }
}

/// 校验所有配方均唯一注册，周期为正，且设备、模式、输入输出引用有效。
#[test]
fn all_recipes_are_valid_and_unique() {
    let all: Vec<_> = CATALOG.recipes().collect();
    assert_eq!(all.len(), RecipeId::COUNT);
    let mut seen = HashSet::new();
    for r in all {
        assert!(seen.insert(r.id), "发现重复注册的配方标识：{:?}", r.id);
        assert!(r.duration_secs > 0.0, "配方 {:?} 的制作周期必须大于 0", r.id);
        assert!(!r.buildings.is_empty(), "配方 {:?} 必须至少指定一台执行设备", r.id);
        for &b in r.buildings {
            let building = CATALOG.building(b);
            if let Some(req_mode) = r.building_mode {
                assert!(
                    building.modes.contains(&req_mode),
                    "配方 {:?} 要求运行模式 {:?}，但设备 {:?} 不支持该模式",
                    r.id,
                    req_mode,
                    b
                );
            }
        }
        for i in r.inputs {
            assert!(i.amount > 0.0, "配方 {:?} 存在非正输入量", r.id);
            let _ = CATALOG.item(i.item);
        }
        for o in r.outputs {
            assert!(o.amount > 0.0, "配方 {:?} 存在非正输出量", r.id);
            let _ = CATALOG.item(o.item);
        }
        for m in r.activation_inputs {
            assert!(m.per_min > 0.0, "配方 {:?} 存在非正激活消耗速率", r.id);
            let _ = CATALOG.item(m.item);
        }
        if let Some(env) = r.environment {
            assert!(env.units > 0, "配方 {:?} 环境需求单位数必须大于 0", r.id);
            let _ = CATALOG.building(env.emitter);
        }
    }
}

/// 校验默认优先级规则中列出的配方均确实产出对应物品，且所有多配方物品均已显式声明优先级。
#[test]
fn priority_rules_only_reference_producing_recipes() {
    let mut covered_items = HashSet::new();
    for rule in CATALOG.priorities() {
        assert!(
            covered_items.insert(rule.item),
            "物品 {:?} 存在重复的默认优先级规则",
            rule.item
        );
        for &recipe_id in rule.recipes {
            let recipe = CATALOG.recipe(recipe_id);
            assert!(
                recipe.output_rate_per_min(rule.item) > 0.0,
                "物品 {:?} 的默认优先级规则错误引用了不产出该物品的配方 {:?}",
                rule.item,
                recipe_id
            );
        }
    }
    for &item in ItemId::ALL {
        let producers = CATALOG.recipes_producing(item);
        if producers.len() > 1 {
            // 仅作为副产物出现的物品不要求显式优先级。
            let has_primary = producers.iter().any(|r| {
                r.outputs.len() == 1 || r.outputs.first().is_some_and(|o| o.item == item)
            });
            if has_primary {
                assert!(
                    covered_items.contains(&item),
                    "多配方物品 {:?}（{}）尚未在 recipes/priorities.rs 中显式声明默认优先级",
                    item,
                    CATALOG.item(item).name
                );
            }
        }
    }
}

/// 校验默认候选配方图严格为无环前向树（排除合法的种植↔采种正增益环与副产物回收环后，严禁存在任何倒车环）。
#[test]
fn default_recipe_graph_has_no_unintended_cycles() {
    use std::collections::BTreeMap;

    // 识别副产专属物品（无独立主产出配方），用于放行合法副产回收边。
    let mut byproduct_only = HashSet::new();
    for &item in ItemId::ALL {
        let producers = CATALOG.recipes_producing(item);
        if !producers.is_empty()
            && !producers.iter().any(|r| {
                r.outputs.len() == 1 || r.outputs.first().is_some_and(|o| o.item == item)
            })
        {
            byproduct_only.insert(item);
        }
    }

    // 构建默认候选有向依赖图：item -> 净输入上游 item 集合
    let mut adj: BTreeMap<ItemId, Vec<(RecipeId, ItemId)>> = BTreeMap::new();
    for &item in ItemId::ALL {
        if byproduct_only.contains(&item) {
            continue;
        }
        for rid in CATALOG.default_recipes_for(item) {
            let r = CATALOG.recipe(rid);
            // 放行合法的农作正增益循环（种植机 ↔ 采种机）。
            if matches!(
                r.default_building(),
                BuildingId::PlantingUnit | BuildingId::SeedPickingUnit
            ) {
                continue;
            }
            for input in r.inputs {
                let net_in =
                    r.input_rate_per_min(input.item) - r.output_rate_per_min(input.item);
                if net_in > 0.0 && !byproduct_only.contains(&input.item) {
                    adj.entry(item).or_default().push((rid, input.item));
                }
            }
        }
    }

    // 三色 DFS 检环：0=未访问, 1=访问栈中, 2=已完成。
    fn dfs(
        u: ItemId,
        adj: &BTreeMap<ItemId, Vec<(RecipeId, ItemId)>>,
        state: &mut BTreeMap<ItemId, u8>,
        stack: &mut Vec<(ItemId, RecipeId)>,
    ) {
        state.insert(u, 1);
        if let Some(edges) = adj.get(&u) {
            for &(rid, v) in edges {
                stack.push((u, rid));
                match *state.get(&v).unwrap_or(&0) {
                    0 => dfs(v, adj, state, stack),
                    1 => {
                        let pos = stack.iter().position(|(x, _)| *x == v).unwrap();
                        let path: Vec<String> = stack[pos..]
                            .iter()
                            .map(|(x, r)| {
                                format!("{} ─[{}]→", CATALOG.item(*x).name, CATALOG.recipe(*r).name)
                            })
                            .collect();
                        panic!(
                            "默认候选配方图存在非法倒车环路：{} {}",
                            path.join(" "),
                            CATALOG.item(v).name
                        );
                    }
                    _ => {}
                }
                stack.pop();
            }
        }
        state.insert(u, 2);
    }

    let mut state = BTreeMap::new();
    let mut stack = Vec::new();
    for &item in ItemId::ALL {
        if *state.get(&item).unwrap_or(&0) == 0 {
            dfs(item, &adj, &mut state, &mut stack);
        }
    }
}

/// 校验局部返料型阵列配方不会被误识别为原料的主生产配方。
#[test]
fn return_loop_recipes_are_not_primary_producers() {
    let xiranite_producers: Vec<RecipeId> = CATALOG
        .recipes_producing(ItemId::Xiranite)
        .into_iter()
        .map(|r| r.id)
        .collect();
    assert!(!xiranite_producers.contains(&RecipeId::FormEquiraniteT1));
    assert!(xiranite_producers.contains(&RecipeId::XiraniteFromCarbon));
}

/// 校验各建筑分类与各设备配方表均严格按引入版本 `v1.0 → v1.7` 非递减排列。
#[test]
fn buildings_and_recipes_follow_version_order() {
    for group in buildings::BUILDING_GROUPS {
        for pair in group.windows(2) {
            assert!(
                pair[0].introduced_in <= pair[1].introduced_in,
                "建筑排序违反版本先后顺序：{:?} ({}) 排在了 {:?} ({}) 之前",
                pair[0].id,
                pair[0].introduced_in,
                pair[1].id,
                pair[1].introduced_in
            );
        }
    }
    for group in recipes::RECIPE_GROUPS {
        for pair in group.windows(2) {
            assert!(
                pair[0].introduced_in <= pair[1].introduced_in,
                "配方排序违反版本先后顺序：{:?} ({}) 排在了 {:?} ({}) 之前",
                pair[0].id,
                pair[0].introduced_in,
                pair[1].id,
                pair[1].introduced_in
            );
        }
    }
}

/// 校验所有地区预设存在、包含工业基地、基地按解锁版本排序，且管道与边界存取线约束一致。
#[test]
fn all_regions_exist_and_have_bases() {
    assert_eq!(CATALOG.regions().len(), RegionId::COUNT);
    for &id in RegionId::ALL {
        let region = CATALOG.region(id);
        assert!(!region.bases.is_empty(), "地区 {:?} 缺少基地配置", id);
        for pair in region.bases.windows(2) {
            assert!(
                pair[0].introduced_in <= pair[1].introduced_in,
                "地区 {:?} 的基地排序违反版本先后顺序：{} ({}) 排在了 {} ({}) 之前",
                id,
                pair[0].name,
                pair[0].introduced_in,
                pair[1].name,
                pair[1].introduced_in
            );
        }
        let mut seen_zones = HashSet::new();
        for base in region.bases {
            assert_eq!(
                base.region, id,
                "基地 {} 的所属地区 {:?} 与所在地区表 {:?} 不一致",
                base.name, base.region, id
            );
            assert!(
                !base.zone.is_empty() && !base.zone_name.is_empty() && !base.name.is_empty(),
                "地区 {:?} 存在空区域或空建设点名称",
                id
            );
            assert!(
                seen_zones.insert(base.zone),
                "地区 {:?} 中存在重复的区域标识 {}",
                id,
                base.zone
            );
            assert_eq!(
                CATALOG.base(id, base.zone),
                Some(base),
                "应能通过 (region={:?}, zone={}) 唯一定位基地",
                id,
                base.zone
            );
            if !region.supports_pipes {
                assert!(
                    base.max_pipe_logistics.is_none(),
                    "不支持管道的地区 {:?} 中的基地 {} 不应设置管道上限",
                    id,
                    base.name
                );
            }
            if let WarehouseBusSpec::FixedPerimeter { edges } = base.warehouse_bus {
                assert!(
                    !edges.is_empty(),
                    "基地 {} 的界外存取线至少需要声明一条边界方向",
                    base.name
                );
                let unique: HashSet<_> = edges.iter().copied().collect();
                assert_eq!(
                    unique.len(),
                    edges.len(),
                    "基地 {} 的界外存取线存在重复边界方向",
                    base.name
                );
            }
        }
    }
}

/// 校验内置组合配方标识唯一、不与原子配方冲突，且对其主产出物品净产出严格为正。
#[test]
fn composite_recipes_are_valid_and_unique() {
    let mut ids = HashSet::new();
    let mut names = HashSet::new();
    let atomic_ids: HashSet<&str> = CATALOG.recipes().map(|r| r.id.as_str()).collect();
    let atomic_names: HashSet<&str> = CATALOG.recipes().map(|r| r.name).collect();

    for comp in CATALOG.composite_recipes() {
        assert!(ids.insert(comp.id), "组合配方 ID 重复：{}", comp.id);
        assert!(names.insert(comp.name), "组合配方名称重复：{}", comp.name);
        assert!(
            !atomic_ids.contains(comp.id),
            "组合配方 ID 与原子配方冲突：{}",
            comp.id
        );
        assert!(
            !atomic_names.contains(comp.name),
            "组合配方名称与原子配方冲突：{}",
            comp.name
        );
        assert!(!comp.members.is_empty(), "组合配方 {} 成员不能为空", comp.id);

        let mut net_primary = 0.0;
        for m in comp.members {
            assert!(
                m.machines.is_finite() && m.machines > 0.0,
                "组合配方 {} 成员 {:?} 配比非法",
                comp.id,
                m.recipe
            );
            let r = CATALOG.recipe(m.recipe);
            net_primary += m.machines
                * (r.output_rate_per_min(comp.primary_output)
                    - r.input_rate_per_min(comp.primary_output));
        }
        assert!(
            net_primary > 1e-6,
            "组合配方 {} 对主产出 {:?} 的净产出必须为正（当前 {}）",
            comp.id,
            comp.primary_output,
            net_primary
        );
    }
}
