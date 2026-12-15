//! 目录驱动的设备契约测试。
//!
//! 以全量 `aic-data` 设备目录为输入：
//! - 每个设备 × 每个运行模式都能通过静态校验并编译成与原型对应的行为；
//! - 每个 `Machine` / `Reactor` / 热能发电设备的候选配方都能把产物结算到正确缓存；
//! - 反应池的共享槽位、并发通道与输出选品配置各自生效。

use std::collections::BTreeMap;
use std::sync::Arc;

use aic_data::{
    BuildingId, BuildingMode, BuildingRole, CATALOG, ItemId, PortFlow, PortKind, RegionId,
};
use aic_sim::compiler::{CompiledRegion, DeviceBehavior, region_compile};
use aic_sim::factory::schema::IssueSeverity;
use aic_sim::world::{ActiveChannel, SlotLimit};
use aic_sim::{BaseFactory, BuildingPlacement, PowerMode, SimOptions, SimWorld, factory_validate};

/// 测试设备统一放在武陵城基地中部，周围留足最大 27×3 底座的展开空间。
const DEVICE_POS: [u16; 2] = [20, 20];

/// 构造一份默认字段的基地建筑摆放。
fn placement(kind: BuildingId, pos: [u16; 2], mode: Option<BuildingMode>) -> BuildingPlacement {
    BuildingPlacement {
        kind,
        pos,
        rot: 0,
        mode,
        item: None,
        rate: None,
        limit: None,
        disabled: false,
        storage_mode: false,
        initial_items: BTreeMap::new(),
        projections: Vec::new(),
        auto_clear: false,
        outputs: BTreeMap::new(),
        source: None,
        sink: false,
    }
}

/// 构造包含单台设备的最小基地工厂；北侧 4 座供电桩保证任意设备底座都能落在供电覆盖内。
fn build_factory(device: BuildingPlacement) -> BaseFactory {
    let mut buildings = vec![device];
    for x in [15, 25, 35, 45] {
        buildings.push(placement(
            BuildingId::RelayTower,
            [x, 16],
            Some(BuildingMode::Normal),
        ));
    }
    BaseFactory {
        buildings,
        ..BaseFactory::default()
    }
}

/// 把一台设备放入武陵城基地并编译为完整地区拓扑。
fn compile_placement(device: BuildingPlacement) -> Arc<CompiledRegion> {
    let base = CATALOG
        .base(RegionId::Wuling, "city")
        .expect("武陵城基地应存在于静态目录中");
    let factory = build_factory(device);
    let compiled = region_compile(RegionId::Wuling, &[(base, &factory)]).unwrap_or_else(|err| {
        panic!(
            "设备 {:?} 的最小编译场景应通过静态校验：{err:?}",
            factory.buildings[0].kind
        )
    });
    Arc::new(compiled)
}

/// 编译指定设备的单个运行模式，返回包含该设备的完整地区拓扑（设备索引恒为 0）。
///
/// 对支持自动清槽的反应池打开 `auto_clear`，一并验证该开关的编译期映射。
fn compile_device(kind: BuildingId, mode: BuildingMode) -> Arc<CompiledRegion> {
    let mut device = placement(kind, DEVICE_POS, Some(mode));
    if matches!(
        CATALOG.building(kind).role,
        BuildingRole::Reactor {
            auto_clear_blocked_channels: Some(_),
            ..
        }
    ) {
        device.auto_clear = true;
    }
    compile_placement(device)
}

/// 判断某个建筑原型是否属于需要按模式验证运行行为的设备类建筑。
fn is_device_role(role: BuildingRole) -> bool {
    matches!(
        role,
        BuildingRole::Machine { .. }
            | BuildingRole::Reactor { .. }
            | BuildingRole::ThermalGenerator { .. }
            | BuildingRole::EnvironmentEmitter { .. }
            | BuildingRole::Extractor
    )
}

/// 校验全量设备在所有支持模式下都能编译成功，且运行行为与建筑原型一致。
#[test]
fn every_device_mode_compiles_into_matching_behavior() {
    let mut compiled_modes = 0;

    for def in CATALOG.buildings() {
        if !is_device_role(def.role) {
            continue;
        }
        for &mode in def.modes {
            let compiled = compile_device(def.id, mode);
            let device = &compiled.devices[0];
            assert_eq!(device.kind, def.id);

            match &def.role {
                BuildingRole::Machine { slot_cap, .. } => {
                    let layout = def
                        .machine_slot_layout(mode)
                        .expect("有候选配方的常规生产设备必须声明槽位布局");
                    match &device.behavior {
                        DeviceBehavior::Machine {
                            candidate_recipes,
                            slot_cap: actual_slot_cap,
                            input_slots,
                            output_slots,
                            ..
                        } => {
                            assert_eq!(
                                actual_slot_cap, slot_cap,
                                "设备 {:?} 的模式 {:?} 单槽上限应与原型一致",
                                def.id, mode
                            );
                            assert_eq!(
                                input_slots,
                                &SlotLimit::Separate(layout.input),
                                "设备 {:?} 的模式 {:?} 输入槽位应与布局一致",
                                def.id,
                                mode
                            );
                            assert_eq!(
                                output_slots,
                                &SlotLimit::Separate(layout.output),
                                "设备 {:?} 的模式 {:?} 输出槽位应与布局一致",
                                def.id,
                                mode
                            );
                            assert!(
                                !candidate_recipes.is_empty(),
                                "设备 {:?} 的模式 {:?} 应有候选配方",
                                def.id,
                                mode
                            );
                        }
                        other => panic!(
                            "设备 {:?} 的模式 {:?} 应编译为 Machine，实际为 {:?}",
                            def.id, mode, other
                        ),
                    }
                }
                BuildingRole::Reactor {
                    slot_cap,
                    shared_slots,
                    max_channels,
                    auto_clear_blocked_channels,
                } => match &device.behavior {
                    DeviceBehavior::Reactor {
                        candidate_recipes,
                        slot_cap: actual_slot_cap,
                        shared_slots: actual_shared_slots,
                        max_channels: actual_max_channels,
                        auto_clear_blocked_channels: actual_auto_clear,
                        ..
                    } => {
                        assert_eq!(actual_slot_cap, slot_cap);
                        assert_eq!(*actual_shared_slots, usize::from(*shared_slots));
                        assert_eq!(*actual_max_channels, usize::from(*max_channels));
                        assert_eq!(
                            *actual_auto_clear,
                            auto_clear_blocked_channels.map(usize::from)
                        );
                        assert!(
                            !candidate_recipes.is_empty(),
                            "反应池 {:?} 的模式 {:?} 应有候选配方",
                            def.id,
                            mode
                        );
                    }
                    other => panic!(
                        "设备 {:?} 的模式 {:?} 应编译为 Reactor，实际为 {:?}",
                        def.id, mode, other
                    ),
                },
                BuildingRole::ThermalGenerator { slot_cap } => match &device.behavior {
                    DeviceBehavior::ThermalGenerator {
                        candidate_recipes,
                        slot_cap: actual_slot_cap,
                        ..
                    } => {
                        assert_eq!(actual_slot_cap, slot_cap);
                        assert!(
                            !candidate_recipes.is_empty(),
                            "热能发电设备 {:?} 的模式 {:?} 应有候选配方",
                            def.id,
                            mode
                        );
                    }
                    other => panic!(
                        "设备 {:?} 的模式 {:?} 应编译为 ThermalGenerator，实际为 {:?}",
                        def.id, mode, other
                    ),
                },
                BuildingRole::EnvironmentEmitter {
                    default_maintenance_recipe,
                    ..
                } => match &device.behavior {
                    DeviceBehavior::EnvironmentEmitter {
                        maintenance_recipes,
                        ..
                    } => {
                        assert!(
                            maintenance_recipes.contains(default_maintenance_recipe),
                            "环境发射器 {:?} 的默认维持配方应出现在候选列表中",
                            def.id
                        );
                    }
                    other => panic!(
                        "设备 {:?} 的模式 {:?} 应编译为 EnvironmentEmitter，实际为 {:?}",
                        def.id, mode, other
                    ),
                },
                BuildingRole::Extractor => assert!(
                    matches!(device.behavior, DeviceBehavior::Passive),
                    "源头采集设备 {:?} 的模式 {:?} 应为 Passive 行为",
                    def.id,
                    mode
                ),
                _ => unreachable!("is_device_role 已过滤非设备类建筑"),
            }

            compiled_modes += 1;
        }
    }

    assert_eq!(compiled_modes, 40, "当前目录应有 40 个设备运行模式被覆盖");
}

/// 校验每条候选配方都能在没有外部物流的隔离世界中完成结算并记入产出。
///
/// 直接把已完成加工的通道注入设备，绕开原料积累与启动流程，专注验证
/// “配方产物 → 正确缓存”的结算路径不会被槽位或物态规则错误拒绝。
#[test]
fn every_candidate_recipe_settles_its_products() {
    let mut checked_recipes = 0;

    for def in CATALOG.buildings() {
        if !matches!(
            def.role,
            BuildingRole::Machine { .. }
                | BuildingRole::Reactor { .. }
                | BuildingRole::ThermalGenerator { .. }
        ) {
            continue;
        }
        for &mode in def.modes {
            let compiled = compile_device(def.id, mode);
            let candidate_recipes = match &compiled.devices[0].behavior {
                DeviceBehavior::Machine {
                    candidate_recipes, ..
                }
                | DeviceBehavior::Reactor {
                    candidate_recipes, ..
                }
                | DeviceBehavior::ThermalGenerator {
                    candidate_recipes, ..
                } => candidate_recipes.clone(),
                other => panic!("设备 {:?} 的模式 {:?} 不应编译为 {:?}", def.id, mode, other),
            };

            for rid in candidate_recipes {
                let recipe = CATALOG.recipe(rid);
                let mut world = SimWorld::new(
                    compiled.clone(),
                    SimOptions {
                        power_mode: PowerMode::Infinite,
                        ..SimOptions::default()
                    },
                );
                world.devices[0].channels.push(ActiveChannel {
                    recipe: rid,
                    remaining_ticks: 0,
                    output_branch: None,
                });
                let produced_before = world.metrics.produced.clone();

                assert!(
                    world.step(),
                    "设备 {:?} 的模式 {:?} 完成配方 {:?} 时不应提前终止",
                    def.id,
                    mode,
                    rid
                );
                assert_eq!(
                    world.metrics.devices[0].completed_cycles, 1,
                    "设备 {:?} 的模式 {:?} 应以一条完成周期结算配方 {:?}",
                    def.id, mode, rid
                );

                for output in recipe.outputs {
                    let produced = world.metrics.produced[output.item.index()]
                        - produced_before[output.item.index()];
                    assert_eq!(
                        produced,
                        u64::from(output.amount.round() as u32),
                        "设备 {:?} 的模式 {:?} 结算配方 {:?} 时应产出正确数量的 {:?}",
                        def.id,
                        mode,
                        rid,
                        output.item
                    );
                }

                checked_recipes += 1;
            }
        }
    }

    assert!(
        checked_recipes > 0,
        "全量设备候选配方的结算路径应有实际覆盖"
    );
}

/// 校验反应池的共享槽位数、并发通道数与输出选品配置映射互相独立。
#[test]
fn reactor_shared_slots_channels_and_output_selection_are_wired() {
    for (kind, shared_slots, max_channels) in [
        (BuildingId::ReactorCrucible, 5, 4),
        (BuildingId::ReactorCrucibleExpanded, 8, 8),
    ] {
        let compiled = compile_device(kind, BuildingMode::Liquid);
        let DeviceBehavior::Reactor {
            shared_slots: actual_shared_slots,
            max_channels: actual_max_channels,
            ..
        } = &compiled.devices[0].behavior
        else {
            panic!("{kind:?} 应编译为 Reactor");
        };
        assert_eq!(*actual_shared_slots, shared_slots);
        assert_eq!(*actual_max_channels, max_channels);

        let output_ports: Vec<_> = compiled.devices[0]
            .ports
            .iter()
            .filter(|port| port.flow == PortFlow::Output)
            .collect();
        assert_eq!(
            output_ports.len(),
            if kind == BuildingId::ReactorCrucible {
                4
            } else {
                6
            },
            "{kind:?} 的输出口数量应与端口表一致"
        );
        assert!(
            output_ports.iter().all(|port| port.item_filter.is_none()),
            "{kind:?} 未配置输出选品时所有输出口都不应带过滤项"
        );

        // 只给传送带共用的 solid 槽配置选品，两条管道出口各自保持独立。
        let solid_item = ItemId::Xiranite;
        let mut configured = placement(kind, DEVICE_POS, Some(BuildingMode::Liquid));
        configured.outputs.insert("solid".to_string(), solid_item);
        let compiled = compile_placement(configured);
        let belt_filters: Vec<_> = compiled.devices[0]
            .ports
            .iter()
            .filter(|port| port.flow == PortFlow::Output && port.kind == PortKind::Belt)
            .map(|port| port.item_filter)
            .collect();
        let expected_belts = if kind == BuildingId::ReactorCrucible {
            2
        } else {
            4
        };
        assert_eq!(
            belt_filters,
            vec![Some(solid_item); expected_belts],
            "{kind:?} 的 solid 选品应同时作用于所有传送带出口"
        );
        assert!(
            compiled.devices[0]
                .ports
                .iter()
                .filter(|port| port.flow == PortFlow::Output && port.kind == PortKind::Pipe)
                .all(|port| port.item_filter.is_none()),
            "{kind:?} 的 solid 选品不应影响管道出口"
        );
    }
}

/// 校验「反应池未配置输出选品」以 info 报告，而不是错误或告警。
#[test]
fn unselected_reactor_output_is_reported_as_info() {
    let base = CATALOG
        .base(RegionId::Wuling, "city")
        .expect("武陵城基地应存在于静态目录中");

    let unselected = build_factory(placement(
        BuildingId::ReactorCrucible,
        DEVICE_POS,
        Some(BuildingMode::Liquid),
    ));
    let report = factory_validate(base, &unselected).unwrap();
    assert!(report.is_valid(), "未配置选品仍然合法，只是不会出料");
    assert!(report.warnings.is_empty(), "未配置选品不应计为告警");
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.severity == IssueSeverity::Info
                && issue.message.contains("未配置输出选品")),
        "应以 info 级别报告未配置输出选品"
    );
    assert!(
        report
            .infos
            .iter()
            .any(|message| message.contains("未配置输出选品"))
    );

    let mut configured = placement(
        BuildingId::ReactorCrucible,
        DEVICE_POS,
        Some(BuildingMode::Liquid),
    );
    configured
        .outputs
        .insert("solid".to_string(), ItemId::Xiranite);
    let report = factory_validate(base, &build_factory(configured)).unwrap();
    assert!(
        report
            .infos
            .iter()
            .all(|message| !message.contains("未配置输出选品")),
        "已配置选品时不应再报告该提示"
    );
}
