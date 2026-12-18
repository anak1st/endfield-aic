//! 静态游戏数据完整性与不变量自检测试。
//!
//! 在编译测试期拦截：重复注册、遗漏枚举项、端口坐标越界、模式不兼容、
//! 版本排序倒挂、地区基地约束冲突等常见数据录入错误。

use std::collections::HashSet;

use crate::{
    BuildingId, BuildingRole, CATALOG, ENVIRONMENT_DOMAINS, EnvironmentKind,
    FORMATION_BELTS_PER_ZONE, FORMATION_CELLS_PER_BELT, FORMATION_CELLS_PER_ZONE,
    FORMATION_DOMAINS, FORMATION_RULES, FORMATION_ZONE_SIDE, FormationKind, HeightRange, ItemId,
    PortFlow, RecipeBuildings, RecipeId, RecipeKind, RegionId, WarehouseBusSpec, buildings,
    environment_domain, formation_domain, formation_rule, recipes,
};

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
        assert!(
            b.width > 0 && b.height > 0,
            "建筑 {:?} 占地尺寸必须大于 0",
            b.id
        );
        assert!(
            !b.modes.is_empty(),
            "建筑 {:?} 至少需要声明一种运行模式",
            b.id
        );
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
            if let Some(slot) = port.slot {
                assert!(
                    !slot.is_empty()
                        && slot
                            .chars()
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
                    "建筑 {:?} 的端口槽位名 {:?} 必须为非空 snake_case",
                    b.id,
                    slot
                );
                assert_eq!(
                    port.flow,
                    PortFlow::Output,
                    "建筑 {:?} 的可配置槽位 {:?} 仅允许声明在输出端口上",
                    b.id,
                    slot
                );
            }
        }
        if b.role == BuildingRole::EnvironmentEmitter {
            assert!(
                ENVIRONMENT_DOMAINS
                    .iter()
                    .any(|domain| domain.emitters.iter().any(|e| e.building == b.id)),
                "环境发射器 {:?} 必须登记在环境域能力表中",
                b.id
            );
        }
        for r in b.ranges {
            assert!(
                r.rect.width > 0 && r.rect.height > 0,
                "建筑 {:?} 的覆盖范围宽高必须大于 0",
                b.id
            );
        }
    }
}

/// 校验碰撞高度范围：管道只占高度 3，管道准入口同为悬空高度 3，带支架的管道功能件占 1~3。
#[test]
fn collision_height_ranges_follow_device_kinds() {
    let pipe = CATALOG.building(BuildingId::Pipe);
    assert_eq!(pipe.height_range, HeightRange::SUSPENDED);
    assert_eq!(
        CATALOG.building(BuildingId::PipeAdmission).height_range,
        HeightRange::SUSPENDED
    );
    for kind in [
        BuildingId::PipeSplitter,
        BuildingId::PipeConverger,
        BuildingId::PipeConnector,
    ] {
        assert_eq!(
            CATALOG.building(kind).height_range,
            HeightRange::FULL,
            "{:?} 应占据高度 1~3",
            kind
        );
    }
    for kind in [
        BuildingId::Belt,
        BuildingId::BeltSplitter,
        BuildingId::WarehouseBusSource,
        BuildingId::WarehouseBusSegment,
        BuildingId::WarehouseLoader,
        BuildingId::WarehouseUnloader,
    ] {
        assert_eq!(
            CATALOG.building(kind).height_range,
            HeightRange::GROUND,
            "{:?} 应只占据高度 1",
            kind
        );
    }
    assert!(pipe.collides_with(CATALOG.building(BuildingId::RefiningUnit)));
    assert!(!pipe.collides_with(CATALOG.building(BuildingId::Belt)));
    assert!(
        !CATALOG
            .building(BuildingId::PipeAdmission)
            .collides_with(CATALOG.building(BuildingId::WarehouseUnloader))
    );
    assert!(
        CATALOG
            .building(BuildingId::PipeSplitter)
            .collides_with(CATALOG.building(BuildingId::Belt))
    );
}

/// 校验气体散布机覆盖四种气体环境，且每种环境只消耗对应的气体物品。
#[test]
fn gas_disperser_covers_four_gas_environments() {
    let expected = [
        (
            RecipeId::DisperseInergen,
            ItemId::Inergen,
            EnvironmentKind::InertGas,
        ),
        (
            RecipeId::DisperseAcridgen,
            ItemId::Acridgen,
            EnvironmentKind::AcidGas,
        ),
        (
            RecipeId::DisperseSteam,
            ItemId::Steam,
            EnvironmentKind::WaterVapor,
        ),
        (
            RecipeId::DisperseXiragen,
            ItemId::Xiragen,
            EnvironmentKind::Xiragen,
        ),
    ];
    for (recipe_id, item, kind) in expected {
        let recipe = CATALOG.recipe(recipe_id);
        assert!(recipe.buildings.contains(&BuildingId::GasDispersingUnit));
        assert_eq!(
            recipe.kind.emitted_environment(),
            Some(kind),
            "配方 {:?} 应发射对应气体环境",
            recipe_id
        );
        assert_eq!(
            recipe.inputs.len(),
            1,
            "配方 {:?} 应只消耗一种气体物品",
            recipe_id
        );
        assert_eq!(recipe.inputs[0].item, item);
        assert!(
            (recipe.input_rate_per_min(item) - 6.0).abs() < 1e-6,
            "配方 {:?} 的维持消耗应为 6/min",
            recipe_id
        );
    }
}

/// 校验物品燃料属性与热能池发电配方一一对应，且功率与燃烧时长完全一致。
#[test]
fn item_fuels_match_power_generation_recipes() {
    let mut fuel_items: HashSet<ItemId> = CATALOG
        .items()
        .filter(|i| i.fuel.is_some())
        .map(|i| i.id)
        .collect();
    assert!(!fuel_items.is_empty(), "应至少存在一种燃料物品");

    for r in CATALOG.recipes() {
        if let RecipeKind::PowerGeneration { power_w } = r.kind {
            assert_eq!(r.inputs.len(), 1, "发电配方 {:?} 应恰好消耗 1 种燃料", r.id);
            let item = CATALOG.item(r.inputs[0].item);
            let spec = item.fuel.unwrap_or_else(|| {
                panic!(
                    "发电配方 {:?} 消耗的物品 {:?} 未声明 fuel 属性",
                    r.id, item.id
                )
            });
            assert_eq!(
                spec.power_w, power_w,
                "物品 {:?} 与配方 {:?} 的发电功率不一致",
                item.id, r.id
            );
            assert_eq!(
                spec.burn_secs as f64, r.duration_secs,
                "物品 {:?} 与配方 {:?} 的燃烧时长不一致",
                item.id, r.id
            );
            assert!(
                fuel_items.remove(&item.id),
                "物品 {:?} 存在重复的发电配方 {:?}",
                item.id,
                r.id
            );
        }
    }
    assert!(
        fuel_items.is_empty(),
        "存在声明了 fuel 属性但缺少发电配方的物品：{fuel_items:?}"
    );
}

/// 校验阵列原地转化静态规则表完整覆盖三类相位，且转化前后均为固态物品。
#[test]
fn formation_rules_cover_all_phases_and_valid_solids() {
    for phase in [
        FormationKind::Light,
        FormationKind::Dark,
        FormationKind::Equilibrium,
    ] {
        let rule = crate::formation_rule(phase);
        assert!(rule.period_secs > 0, "阵列相位 {:?} 周期必须大于 0", phase);
        assert!(
            !rule.layer_ratios_pct.is_empty(),
            "阵列相位 {:?} 缺少叠层比例",
            phase
        );
        assert!(
            !rule.conversions.is_empty(),
            "阵列相位 {:?} 缺少物品转化映射",
            phase
        );
        for &(from, to) in rule.conversions {
            assert!(
                CATALOG.item(from).matter.is_solid() && CATALOG.item(to).matter.is_solid(),
                "阵列转化 {:?} -> {:?} 必须均为固态物品",
                from,
                to
            );
        }
    }
    assert_eq!(FORMATION_RULES.len(), 3);
    for rule in FORMATION_RULES {
        assert!(rule.formation_units_per_layer > 0);
    }
    assert_eq!(FORMATION_ZONE_SIDE, 5);
    assert_eq!(FORMATION_BELTS_PER_ZONE, 5);
    assert_eq!(FORMATION_CELLS_PER_BELT, 5);
    assert_eq!(FORMATION_CELLS_PER_ZONE, 25);
    assert_eq!(
        u16::from(FORMATION_ZONE_SIDE) * u16::from(FORMATION_ZONE_SIDE),
        FORMATION_CELLS_PER_ZONE
    );
    for recipe in CATALOG.recipes() {
        let RecipeKind::Formation { kind } = recipe.kind else {
            continue;
        };
        let rule = formation_rule(kind);
        let tier = usize::from(recipe.formation.expect("阵列配方应声明阵列需求").units)
            / usize::from(rule.formation_units_per_layer);
        let source = recipe.inputs[0].item;
        let converted = recipe.primary_output().expect("阵列配方应有主产物");
        let ratio_pct = rule.ratio_pct_for_layers(tier);
        let expected_outcomes = if ratio_pct < 100 { 2 } else { 1 };
        assert_eq!(recipe.outputs.len(), expected_outcomes);
        let converted_outcome = &recipe.outputs[0];
        assert_eq!(converted_outcome.weight, u32::from(ratio_pct));
        assert_eq!(converted_outcome.outputs.len(), 1);
        assert_eq!(converted_outcome.outputs[0].item, converted);
        assert_eq!(converted_outcome.outputs[0].amount, 1.0);
        assert!(converted_outcome.outputs[0].primary);
        if ratio_pct < 100 {
            let returned_outcome = &recipe.outputs[1];
            assert_eq!(returned_outcome.weight, 100 - u32::from(ratio_pct));
            assert_eq!(returned_outcome.outputs.len(), 1);
            assert_eq!(returned_outcome.outputs[0].item, source);
            assert_eq!(returned_outcome.outputs[0].amount, 1.0);
            assert!(!returned_outcome.outputs[0].primary);
        }
        assert!(
            (recipe.output_rate_per_min(converted)
                - rule.conversion_ratio(tier) * recipe.cycles_per_min())
            .abs()
                < 1e-9
        );
        assert!((recipe.duration_secs - f64::from(rule.period_secs)).abs() < 1e-9);
        assert_eq!(rule.convert(source), Some(converted));
    }
}

/// 校验环境域能力表覆盖全部环境类别、发射设备登记与维持配方互相一致。
#[test]
fn environment_domains_cover_all_kinds_and_consistent_emitters() {
    for &kind in EnvironmentKind::ALL {
        let domain = environment_domain(kind);
        assert_eq!(domain.kind, kind);
        assert!(
            !domain.emitters.is_empty(),
            "环境域 {:?} 至少需要一个候选发射设备",
            kind
        );
        assert!(
            domain.emitters.iter().any(|e| e.preferred),
            "环境域 {:?} 应明确一个默认优先的发射设备",
            kind
        );
        for emitter in domain.emitters {
            assert!(emitter.capacity > 0, "环境发射设备容量必须大于 0");
            let def = CATALOG.building(emitter.building);
            assert_eq!(
                def.role,
                BuildingRole::EnvironmentEmitter,
                "环境域 {:?} 登记了非发射设备 {:?}",
                kind,
                emitter.building
            );
            assert!(
                !emitter.maintenance_recipes.is_empty(),
                "环境发射设备 {:?} 缺少维持配方",
                emitter.building
            );
            for &recipe_id in emitter.maintenance_recipes {
                let recipe = CATALOG.recipe(recipe_id);
                assert!(recipe.buildings.contains(&emitter.building));
                assert!(recipe.kind.is_environment_maintenance());
                assert_eq!(
                    recipe.kind.emitted_environment(),
                    Some(kind),
                    "维持配方 {:?} 不能提供气体环境 {:?}",
                    recipe_id,
                    kind
                );
            }
        }
    }
    for def in CATALOG.buildings() {
        if def.role == BuildingRole::EnvironmentEmitter {
            assert!(
                EnvironmentKind::ALL.iter().any(|&kind| {
                    environment_domain(kind)
                        .emitters
                        .iter()
                        .any(|e| e.building == def.id)
                }),
                "环境发射设备 {:?} 未登记任何环境域能力",
                def.id
            );
        }
    }
    for recipe in CATALOG.recipes() {
        if let Some(env) = recipe.environment {
            assert!(
                env.units > 0,
                "配方 {:?} 的环境需求单位数必须大于 0",
                recipe.id
            );
            assert!(
                !environment_domain(env.kind).emitters.is_empty(),
                "配方 {:?} 引用了没有发射设备的环境域 {:?}",
                recipe.id,
                env.kind
            );
        }
    }
}

/// 校验阵列按明、晦、衡三类分别登记来源能力。
#[test]
fn formation_emitters_are_counted_per_phase() {
    assert_eq!(FORMATION_DOMAINS.len(), FormationKind::ALL.len());
    for &kind in FormationKind::ALL {
        let domain = formation_domain(kind);
        assert_eq!(domain.kind, kind);
        assert!(!domain.emitters.is_empty());
        for emitter in domain.emitters {
            let def = CATALOG.building(emitter.building);
            assert_eq!(
                def.role,
                BuildingRole::FormationEmitter,
                "阵列类型 {kind:?} 登记了非阵列来源设备 {:?}",
                emitter.building
            );
            assert!(emitter.capacity > 0);
            for &recipe_id in emitter.maintenance_recipes {
                let recipe = CATALOG.recipe(recipe_id);
                assert!(recipe.buildings.contains(&emitter.building));
                assert!(recipe.kind.is_formation_maintenance());
            }
        }
    }
    for phase in [FormationKind::Light, FormationKind::Dark] {
        let domain = formation_domain(phase);
        assert_eq!(
            domain.emitters[0].building,
            BuildingId::ForgeOfLuminanceBipolar
        );
        assert_eq!(
            domain.emitters[0].capacity, 2,
            "{phase:?} 的分影明晦炉有两片阵列区"
        );
        assert_eq!(domain.emitters[1].building, BuildingId::ForgeOfLuminance);
        assert_eq!(
            domain.emitters[1].capacity, 1,
            "{phase:?} 的单侧明晦炉有一片阵列区"
        );
    }
    let dual = formation_domain(FormationKind::Equilibrium);
    assert_eq!(dual.emitters.len(), 1, "衡阵列只允许由分影明晦炉成对提供");
    assert_eq!(
        dual.emitters[0].building,
        BuildingId::ForgeOfLuminanceBipolar
    );
    assert_eq!(dual.emitters[0].capacity, 2, "分影明晦炉有明、南两片阵列区");
}

/// 校验所有配方均唯一注册，周期为正，且设备、模式、输入输出引用有效。
#[test]
fn all_recipes_are_valid_and_unique() {
    let all: Vec<_> = CATALOG.recipes().collect();
    assert_eq!(all.len(), RecipeId::COUNT);
    let mut seen = HashSet::new();
    for r in all {
        assert!(seen.insert(r.id), "发现重复注册的配方标识：{:?}", r.id);
        assert!(
            r.duration_secs > 0.0,
            "配方 {:?} 的制作周期必须大于 0",
            r.id
        );
        assert!(
            !r.buildings.is_empty(),
            "配方 {:?} 必须至少指定一台执行设备",
            r.id
        );
        assert!(
            !r.buildings.compatible.contains(&r.buildings.default),
            "配方 {:?} 的兼容设备列表不应重复默认设备",
            r.id
        );
        for b in r.buildings.iter() {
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
        let mut primary_items = HashSet::new();
        for outcome in r.outputs {
            assert!(
                outcome.weight > 0,
                "配方 {:?} 的产出结果权重必须大于 0",
                r.id
            );
            assert!(
                !outcome.outputs.is_empty(),
                "配方 {:?} 的产出结果必须包含至少一种产物",
                r.id
            );
            let mut outcome_primary_count = 0;
            for o in outcome.outputs {
                assert!(o.amount > 0.0, "配方 {:?} 存在非正输出量", r.id);
                let _ = CATALOG.item(o.item);
                if o.primary {
                    outcome_primary_count += 1;
                    primary_items.insert(o.item);
                    assert!(
                        r.has_primary_output(o.item),
                        "配方 {:?} 的主产物 {:?} 不在产出列表中",
                        r.id,
                        o.item
                    );
                }
            }
            assert!(
                outcome_primary_count <= 1,
                "配方 {:?} 的同一产出结果只能有一条主产物",
                r.id
            );
        }
        for m in r.activation_inputs {
            assert!(m.per_min > 0.0, "配方 {:?} 存在非正激活消耗速率", r.id);
            let _ = CATALOG.item(m.item);
        }
        if let Some(env) = r.environment {
            assert!(env.units > 0, "配方 {:?} 环境需求单位数必须大于 0", r.id);
            let _ = environment_domain(env.kind);
        }
        assert_eq!(
            primary_items.len(),
            usize::from(!r.outputs.is_empty()),
            "配方 {:?} 整条配方只允许一个主要产物（有产出时必须声明恰好一个）",
            r.id
        );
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
            let has_primary = producers.iter().any(|r| r.has_primary_output(item));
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

/// 校验两处按资源最优毕业方案确定的默认路线不会再被调换。
#[test]
fn default_priorities_follow_graduation_routes() {
    assert_eq!(
        CATALOG
            .default_recipes_for(ItemId::XiraniteHeavy)
            .first()
            .copied(),
        Some(RecipeId::BalanceHeavyXiranite),
        "重息壤默认应走平衡炉"
    );
    assert_eq!(
        CATALOG
            .default_recipes_for(ItemId::CupriumRedGas)
            .first()
            .copied(),
        Some(RecipeId::GasRedCupriumFromSolid),
        "气态赫铜默认应走固气转化机"
    );
}

/// 校验默认候选配方图严格为无环前向树（排除合法的种植↔采种正增益环与副产物回收环后，严禁存在任何倒车环）。
#[test]
fn default_recipe_graph_has_no_unintended_cycles() {
    use std::collections::BTreeMap;

    // 识别副产专属物品（无独立主产出配方），用于放行合法副产回收边。
    let mut byproduct_only = HashSet::new();
    for &item in ItemId::ALL {
        let producers = CATALOG.recipes_producing(item);
        if !producers.is_empty() && !producers.iter().any(|r| r.has_primary_output(item)) {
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
                let net_in = r.input_rate_per_min(input.item) - r.output_rate_per_min(input.item);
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
    assert!(!xiranite_producers.contains(&RecipeId::FormLuminariteT1));
    assert!(!xiranite_producers.contains(&RecipeId::FormTurbidariteT3));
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

/// 校验所有地区预设存在、包含工业基地、基地按解锁版本排序，且地区能力与边界存取线约束一致。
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
    let valley = CATALOG.region(RegionId::ValleyIv);
    assert!(!valley.supports_pipes);
    assert!(!valley.supports_gas_environment);
    assert!(!valley.supports_formations);
    let wuling = CATALOG.region(RegionId::Wuling);
    assert!(wuling.supports_pipes);
    assert!(wuling.supports_gas_environment);
    assert!(wuling.supports_formations);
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
        assert!(
            !comp.members.is_empty(),
            "组合配方 {} 成员不能为空",
            comp.id
        );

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

/// 校验物品形态、建筑开关/电力特性与阵列叠层查询辅助方法的边界语义。
#[test]
fn schema_helper_methods_enforce_domain_invariants() {
    // 1. 物品只有物态，没有物品级堆叠上限；槽位容量属于设备或容器。
    let solid_def = CATALOG.item(ItemId::OriginiumOre);
    assert_eq!(solid_def.matter(), crate::ItemMatter::Solid);
    assert!(solid_def.matter.is_solid());
    let liquid_def = CATALOG.item(ItemId::WaterClean);
    assert_eq!(liquid_def.matter(), crate::ItemMatter::Liquid);
    assert!(!liquid_def.matter.is_solid());
    let gas_def = CATALOG.item(ItemId::Inergen);
    assert_eq!(gas_def.matter(), crate::ItemMatter::Gas);
    assert!(!gas_def.matter.is_solid());

    // 2. 建筑开关与供电特性：协议核心恒供 200W 且不可关闭；热能池与环境发射器可关闭但不耗电；物流与取存货口不可关闭。
    let core = CATALOG.building(BuildingId::ProtocolCore);
    assert_eq!(core.base_power_output(), 200);
    assert_eq!(core.power_demand(), 0);
    assert!(!core.can_disable());
    assert!(!core.power.requires_grid());

    for id in [
        BuildingId::ThermalBank,
        BuildingId::GasDispersingUnit,
        BuildingId::ForgeOfLuminance,
        BuildingId::ForgeOfLuminanceBipolar,
    ] {
        let def = CATALOG.building(id);
        assert!(def.can_disable(), "设备 {:?} 应支持手动开关", id);
        assert_eq!(def.power_demand(), 0, "设备 {:?} 不应耗电", id);
    }
    for id in [
        BuildingId::WarehouseUnloader,
        BuildingId::WarehouseLoader,
        BuildingId::ConduitInlet,
        BuildingId::ConduitOutlet,
        BuildingId::BeltSplitter,
    ] {
        assert!(
            !CATALOG.building(id).can_disable(),
            "设施 {:?} 不应支持关闭开关",
            id
        );
    }

    // 3. 阵列叠层百分比边界：0 层为 0%，超出上限时钳位至最大层百分比。
    let light = crate::formation_rule(FormationKind::Light);
    assert_eq!(light.ratio_pct_for_layers(0), 0);
    assert_eq!(light.ratio_pct_for_layers(1), 20);
    assert_eq!(light.ratio_pct_for_layers(4), 100);
    assert_eq!(light.ratio_pct_for_layers(9), 100);
    assert_eq!(light.convert(ItemId::Xiranite), Some(ItemId::Luminarite));
    assert_eq!(light.convert(ItemId::OriginiumOre), None);

    let eq = crate::formation_rule(FormationKind::Equilibrium);
    assert_eq!(eq.ratio_pct_for_layers(1), 40);
    assert_eq!(eq.ratio_pct_for_layers(2), 80);
    assert_eq!(eq.ratio_pct_for_layers(5), 80);
}

/// 校验每个常规生产设备的槽位布局与其模式下的全部候选配方精确对应。
#[test]
fn machine_slot_layouts_match_all_mode_recipes() {
    for def in CATALOG.buildings() {
        let BuildingRole::Machine { slot_layouts, .. } = def.role else {
            continue;
        };
        let mut seen_modes = HashSet::new();
        for layout in slot_layouts {
            assert!(
                def.modes.contains(&layout.mode),
                "建筑 {:?} 为未支持的模式 {:?} 声明了槽位布局",
                def.id,
                layout.mode
            );
            assert!(
                seen_modes.insert(layout.mode),
                "建筑 {:?} 的运行模式 {:?} 重复声明了槽位布局",
                def.id,
                layout.mode
            );
        }

        for &mode in def.modes {
            let recipes: Vec<_> = CATALOG
                .recipes()
                .filter(|r| {
                    r.buildings.contains(&def.id)
                        && r.building_mode.is_none_or(|req| req == mode)
                        && !r.kind.is_extraction()
                        && !r.kind.is_formation()
                        && !r.kind.is_environment_maintenance()
                })
                .collect();
            if recipes.is_empty() {
                continue;
            }
            let layout = def.machine_slot_layout(mode).unwrap_or_else(|| {
                panic!(
                    "建筑 {:?} 的运行模式 {:?} 有配方但缺少槽位布局",
                    def.id, mode
                )
            });
            let mut max_solid_inputs = 0u8;
            let mut max_fluid_inputs = 0u8;
            let mut max_solid_outputs = 0u8;
            let mut max_fluid_outputs = 0u8;
            for recipe in recipes {
                let mut solid_inputs = HashSet::new();
                let mut fluid_inputs = HashSet::new();
                for input in recipe.inputs {
                    if CATALOG.item(input.item).matter.is_solid() {
                        solid_inputs.insert(input.item);
                    } else {
                        fluid_inputs.insert(input.item);
                    }
                }
                let mut solid_outputs = HashSet::new();
                let mut fluid_outputs = HashSet::new();
                for (output, _) in recipe.expected_outputs() {
                    if CATALOG.item(output).matter.is_solid() {
                        solid_outputs.insert(output);
                    } else {
                        fluid_outputs.insert(output);
                    }
                }
                let counts = [
                    solid_inputs.len() as u8,
                    fluid_inputs.len() as u8,
                    solid_outputs.len() as u8,
                    fluid_outputs.len() as u8,
                ];
                max_solid_inputs = max_solid_inputs.max(counts[0]);
                max_fluid_inputs = max_fluid_inputs.max(counts[1]);
                max_solid_outputs = max_solid_outputs.max(counts[2]);
                max_fluid_outputs = max_fluid_outputs.max(counts[3]);
                assert!(
                    counts[0] <= layout.input.solid
                        && counts[1] <= layout.input.fluid
                        && counts[2] <= layout.output.solid
                        && counts[3] <= layout.output.fluid,
                    "建筑 {:?} 的模式 {:?} 下配方「{}」所需槽位 {counts:?} 超出布局",
                    def.id,
                    mode,
                    recipe.name
                );
            }
            assert_eq!(
                (
                    layout.input.solid,
                    layout.input.fluid,
                    layout.output.solid,
                    layout.output.fluid
                ),
                (
                    max_solid_inputs,
                    max_fluid_inputs,
                    max_solid_outputs,
                    max_fluid_outputs
                ),
                "建筑 {:?} 的模式 {:?} 槽位布局应与该模式全部配方精确对应",
                def.id,
                mode
            );
        }
    }
}

/// 校验净水节点、给水器、拆解机与矿机/水泵兼容口径与本轮裁定一致。
#[test]
fn machinery_compatibility_and_reduced_processing_scope() {
    use crate::BuildingMode;

    // 净水节点：按 3 个进污口满速处理 360 污水/min 的销毁配方，不产出、不留输出口。
    let purifier = CATALOG.recipe(RecipeId::PurifySewageAtNode);
    assert_eq!(purifier.kind, RecipeKind::Disposal);
    assert!(purifier.outputs.is_empty());
    assert_eq!(purifier.input_rate_per_min(ItemId::Sewage), 360.0);
    let purifier_def = CATALOG.building(BuildingId::WaterPurifierNode);
    assert!(
        purifier_def
            .ports
            .iter()
            .all(|port| port.flow == PortFlow::Input),
        "净水节点简化后只保留 3 个进污管口"
    );
    let purifier_layout = purifier_def
        .machine_slot_layout(BuildingMode::Liquid)
        .expect("净水节点液体模式应有槽位布局");
    assert_eq!(
        (purifier_layout.output.solid, purifier_layout.output.fluid),
        (0, 0)
    );

    // 给水器：两条 0.5s 倾倒销毁配方，无输出槽位。
    for (rid, input) in [
        (RecipeId::DumpCleanWater, ItemId::WaterClean),
        (RecipeId::DumpPrecipitationAcid, ItemId::AcidPrecipitation),
    ] {
        let recipe = CATALOG.recipe(rid);
        assert_eq!(recipe.kind, RecipeKind::Disposal);
        assert_eq!(recipe.duration_secs, 0.5);
        assert!(recipe.outputs.is_empty());
        assert_eq!(recipe.inputs.len(), 1);
        assert_eq!(recipe.inputs[0].item, input);
        assert_eq!(recipe.default_building(), BuildingId::FluidDumper);
    }
    let dumper_layout = CATALOG
        .building(BuildingId::FluidDumper)
        .machine_slot_layout(BuildingMode::Liquid)
        .expect("给水器液体模式应有槽位布局");
    assert_eq!(
        (dumper_layout.input.solid, dumper_layout.input.fluid),
        (0, 1)
    );
    assert_eq!(
        (dumper_layout.output.solid, dumper_layout.output.fluid),
        (0, 0)
    );

    // 拆解机：只覆盖现有 4 种溶液瓶，Normal 模式 1 固入 → 1 固出 + 1 流出。
    let dismantles: Vec<_> = CATALOG
        .recipes()
        .filter(|recipe| recipe.buildings.contains(&BuildingId::DismantlingUnit))
        .collect();
    assert_eq!(dismantles.len(), 4, "拆解机只拆现有 4 种溶液瓶");
    for recipe in dismantles {
        assert!(
            recipe.primary_output().is_some(),
            "拆解机配方应有明确主产物"
        );
        assert_eq!(recipe.building_mode, Some(BuildingMode::Normal));
        assert_eq!(recipe.duration_secs, 2.0);
        assert_eq!(recipe.inputs.len(), 1);
        let outputs = &recipe.outputs[0].outputs;
        assert_eq!(outputs.len(), 2);
        assert!(matches!(
            outputs[0].item,
            ItemId::FerriumBottle | ItemId::CupriumBottle
        ));
        assert!(matches!(
            outputs[1].item,
            ItemId::JincaoSolution | ItemId::YazhenSolution
        ));
    }
    let dismantle_layout = CATALOG
        .building(BuildingId::DismantlingUnit)
        .machine_slot_layout(BuildingMode::Normal)
        .expect("拆解机基础模式应有槽位布局");
    assert_eq!(
        (
            dismantle_layout.input.solid,
            dismantle_layout.input.fluid,
            dismantle_layout.output.solid,
            dismantle_layout.output.fluid
        ),
        (1, 0, 1, 1)
    );

    // 拆解回流不进入默认候选链，避免默认图被逆向闭环污染。
    for (item, forward) in [
        (ItemId::FerriumBottle, RecipeId::MouldFerriumBottle),
        (ItemId::CupriumBottle, RecipeId::MouldCupriumBottle),
        (ItemId::JincaoSolution, RecipeId::MixJincaoSolution),
        (ItemId::YazhenSolution, RecipeId::MixYazhenSolution),
    ] {
        assert_eq!(
            CATALOG.default_recipes_for(item),
            vec![forward],
            "物品 {:?} 的默认候选应只有正向配方",
            item
        );
    }

    // 矿机：普通矿以一代为默认、二代兼容；高阶矿只列二代。
    for rid in [RecipeId::ExtractOriginiumOre, RecipeId::ExtractAmethystOre] {
        assert_eq!(
            CATALOG.recipe(rid).buildings,
            RecipeBuildings::new(
                BuildingId::MiningRigElectric,
                &[BuildingId::MiningRigElectricMk2]
            ),
            "配方 {:?} 应默认一代矿机并兼容二代",
            rid
        );
    }
    assert_eq!(
        CATALOG.recipe(RecipeId::ExtractFerriumOre).buildings,
        RecipeBuildings::new(BuildingId::MiningRigElectricMk2, &[])
    );

    // 水泵：耐酸泵兼容抽清水；抽沉积酸只由耐酸泵执行。
    assert_eq!(
        CATALOG.recipe(RecipeId::PumpCleanWater).buildings,
        RecipeBuildings::new(BuildingId::PumpFluid, &[BuildingId::PumpAcidMk2])
    );
    assert_eq!(
        CATALOG.recipe(RecipeId::PumpPrecipitationAcid).buildings,
        RecipeBuildings::new(BuildingId::PumpAcidMk2, &[])
    );
}
