//! 设备运行场景：反应池清槽、电网停复电、环境锁定、随机产出与满输出槽补结算。

use super::*;

/// 构造扩容反应池双配方输出阻塞场景：清水与一/两种液化粉末共用缓存，
/// 另经北带口送入不参与配方的赤铜矿作为溢流物；可控制第二种粉末与自动清槽开关。
fn overflow_reactor_factory(with_second_powder: bool, auto_clear: bool) -> BaseFactory {
    let mut water_src = place(BuildingId::ConduitOutlet, [6, 10]);
    water_src.source = Some(ItemId::WaterClean);

    let mut u_solid = place(BuildingId::WarehouseUnloader, [8, 6]);
    u_solid.item = Some(ItemId::CupriumOre); // 输出 (9, 6) S -> 经 (9,7)->(11,7)->(11,9) 进 (11,10) N

    let mut u_yazhen = place(BuildingId::WarehouseUnloader, [11, 5]);
    u_yazhen.item = Some(ItemId::YazhenPowder); // 输出 (12, 5) S -> 经 (12,6)->(12,9) 进 (12,10) N

    let mut reactor = place(BuildingId::ReactorCrucibleExpanded, [10, 10]);
    reactor.auto_clear = auto_clear;
    let mut buildings = vec![
        reactor,
        water_src,
        u_solid,
        u_yazhen,
        place(BuildingId::WarehouseBusSource, [6, 2]),
        place(BuildingId::WarehouseBusSource, [10, 1]),
    ];
    let mut belts = vec![
        path(
            Direction::North,
            Direction::South,
            vec![[9, 7], [11, 7], [11, 9]],
        ),
        path(Direction::North, Direction::South, vec![[12, 6], [12, 9]]),
    ];
    let mut init_wh = BTreeMap::from([(ItemId::CupriumOre, 2000), (ItemId::YazhenPowder, 2000)]);

    if with_second_powder {
        let mut u_jincao = place(BuildingId::WarehouseUnloader, [14, 6]);
        u_jincao.item = Some(ItemId::JincaoPowder); // 输出 (15, 6) S -> 经 (15,7)->(13,7)->(13,9) 进 (13,10) N
        buildings.push(u_jincao);
        buildings.push(place(BuildingId::WarehouseBusSource, [14, 2]));
        belts.push(path(
            Direction::North,
            Direction::South,
            vec![[15, 7], [13, 7], [13, 9]],
        ));
        init_wh.insert(ItemId::JincaoPowder, 2000);
    }

    BaseFactory {
        buildings,
        belts,
        pipes: vec![path(Direction::West, Direction::East, vec![[9, 11]])],
        initial_warehouse: init_wh,
        ..BaseFactory::default()
    }
}

/// 校验扩容反应池的通用机制：
/// - 传送带输入口允许任意固态物品进入共享槽；
/// - 仅 1 个输出阻塞通道时不触发清槽；达到 2 个输出阻塞通道时自动清空缓冲槽。
#[test]
fn reactor_accepts_any_solid_and_clears_only_when_two_channels_blocked() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();

    let run_reactor_case = |with_second_powder: bool, auto_clear: bool| {
        let layout = overflow_reactor_factory(with_second_powder, auto_clear);

        simulate_region(
            RegionId::Wuling,
            &[(base, &layout)],
            SimOptions {
                duration_secs: 420,
                warmup_secs: 180,
                power_mode: PowerMode::Infinite,
                ..SimOptions::default()
            },
        )
        .unwrap()
    };

    // 仅 1 条通道阻塞（即使开启开关）：缓冲槽装满 50 个赤铜矿后即停滞，不触发清槽
    let single_blocked = run_reactor_case(false, true);
    let cleared_single = single_blocked
        .machine_stats
        .iter()
        .find(|m| m.building == BuildingId::ReactorCrucibleExpanded)
        .map_or(0, |m| m.overflow_cleared);
    assert_eq!(cleared_single, 0, "仅 1 条通道阻塞时不应触发自动清槽");

    // 2 条通道同时阻塞但未开启 auto_clear 开关：不应触发清槽
    let dual_switch_off = run_reactor_case(true, false);
    let cleared_off = dual_switch_off
        .machine_stats
        .iter()
        .find(|m| m.building == BuildingId::ReactorCrucibleExpanded)
        .map_or(0, |m| m.overflow_cleared);
    assert_eq!(
        cleared_off, 0,
        "关闭 auto_clear 开关时即使双通道阻塞也不应清槽"
    );

    // 2 条通道同时阻塞且开启 auto_clear 开关：触发周期性自动清槽，持续清空传入的非配方固态赤铜矿
    let dual_blocked = run_reactor_case(true, true);
    let cleared_dual = dual_blocked
        .machine_stats
        .iter()
        .find(|m| m.building == BuildingId::ReactorCrucibleExpanded)
        .map_or(0, |m| m.overflow_cleared);
    assert!(cleared_dual > 0, "2 条通道同时输出阻塞时应触发自动清槽");
    let cup_cons = dual_blocked
        .item_stat(ItemId::CupriumOre)
        .map_or(0.0, |s| s.consumed_per_min);
    assert!(
        cup_cons > 10.0,
        "清槽后通过传送带送入的非配方固态物品应计入消耗并持续吸纳，实测 {:.2}/min",
        cup_cons
    );
}

/// 回归：自动清槽在 Phase A 末尾、物流搬运之前执行，同拍新送入的物料不应被本次清槽清掉。
#[test]
fn reactor_auto_clear_precedes_same_tick_logistics() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();
    let factory = overflow_reactor_factory(true, true);
    let compiled = aic_sim::compile_region(RegionId::Wuling, &[(base, &factory)])
        .expect("扩容反应池清槽回归拓扑应可编译");
    let reactor_idx = compiled
        .devices
        .iter()
        .position(|d| d.kind == BuildingId::ReactorCrucibleExpanded)
        .expect("应存在扩容反应池");
    let mut world = aic_sim::SimWorld::new(
        std::sync::Arc::new(compiled),
        SimOptions {
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        },
    );

    let mut observed = None;
    for _ in 0..300 {
        let slots_before = world.device_states()[reactor_idx].inputs.total_count();
        let cleared_before = world.metrics().devices[reactor_idx].overflow_cleared;
        assert!(world.step());
        let cleared = world.metrics().devices[reactor_idx].overflow_cleared - cleared_before;
        if cleared > 0 {
            observed = Some((slots_before, cleared));
            break;
        }
    }

    let (slots_before, cleared) = observed.expect("300 拍内应首次触发反应池自动清槽");
    assert_eq!(
        cleared,
        u64::from(slots_before),
        "本次清槽应只清空物流搬运前已有的 {slots_before} 件，不应把同拍送入的新料计入"
    );
}

/// 校验严格电网模式的断电立即中止、冷启动热能池自恢复以及无限电力模式的行为差异。
#[test]
fn power_mode_strict_handles_blackout_termination_and_thermal_recovery() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();

    // 1. 3 台扩容反应池（300W > 200W 协议核心）且无热能池：严格模式立即中止，无限模式正常跑完。
    let overloaded = BaseFactory {
        buildings: vec![
            place(BuildingId::ReactorCrucibleExpanded, [0, 0]),
            place(BuildingId::ReactorCrucibleExpanded, [7, 0]),
            place(BuildingId::ReactorCrucibleExpanded, [14, 0]),
        ],
        ..BaseFactory::default()
    };
    let strict_fail = simulate_region(
        RegionId::Wuling,
        &[(base, &overloaded)],
        SimOptions {
            duration_secs: 300,
            warmup_secs: 60,
            power_mode: PowerMode::Strict,
            ..SimOptions::default()
        },
    )
    .unwrap();
    assert!(strict_fail.terminated_by_blackout);
    assert_eq!(strict_fail.duration_secs, 0, "无热能池时应在首拍即终止");

    let inf_ok = simulate_region(
        RegionId::Wuling,
        &[(base, &overloaded)],
        SimOptions {
            duration_secs: 300,
            warmup_secs: 60,
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        },
    )
    .unwrap();
    assert!(!inf_ok.terminated_by_blackout);
    assert_eq!(inf_ok.duration_secs, 300);

    // 2. 接入一台带电池供料的热能池：冷启动短暂断电后燃料送达自动点亮电网并零断电稳态运行。
    let mut fuel_unloader = place(BuildingId::WarehouseUnloader, [22, 5]);
    fuel_unloader.item = Some(ItemId::BatteryWulingSc); // (23, 5) S
    let recoverable = BaseFactory {
        buildings: vec![
            place(BuildingId::ReactorCrucibleExpanded, [0, 0]),
            place(BuildingId::ReactorCrucibleExpanded, [7, 0]),
            place(BuildingId::ReactorCrucibleExpanded, [14, 0]),
            fuel_unloader,
            place(BuildingId::ThermalBank, [23, 7]), // 北口 (23, 7) N
            place(BuildingId::WarehouseBusSource, [22, 1]),
        ],
        belts: vec![path(Direction::North, Direction::South, vec![[23, 6]])],
        initial_warehouse: BTreeMap::from([(ItemId::BatteryWulingSc, 50)]),
        ..BaseFactory::default()
    };
    let strict_ok = simulate_region(
        RegionId::Wuling,
        &[(base, &recoverable)],
        SimOptions {
            duration_secs: 300,
            warmup_secs: 60,
            power_mode: PowerMode::Strict,
            ..SimOptions::default()
        },
    )
    .unwrap();
    assert!(
        !strict_ok.terminated_by_blackout,
        "有燃料供料的热能池应在冷启动窗口内自动恢复供电：{:?}",
        strict_ok.warnings
    );
    assert_eq!(
        strict_ok.blackout_ticks, 0,
        "预热后的稳态窗口应保持 0 拍断电"
    );
    assert!(
        (strict_ok.avg_power_generation - 3400.0).abs() < 50.0,
        "稳态发电应为 200W 核心 + 3200W 中容武陵电池 = 3400W，实测 {:.0}W",
        strict_ok.avg_power_generation
    );
}

/// 回归测试：断电终止拍不提前补给地区资源，且被手动关闭的热能池不再计入发电功率。
#[test]
fn blackout_termination_does_not_grant_resources_and_disabled_thermal_yields_zero_power() {
    use aic_sim::save::{
        ActiveChannelSnapshot, DeviceSnapshot, RegionSave, SAVE_FORMAT_VERSION, WorldSnapshot,
    };

    // 1. tick == 0 严格电网下无热能池立即断电中止，不得提前发放 10s 地区矿产。
    let mut bases = BTreeMap::new();
    bases.insert(
        "yinglongguan".to_string(),
        BaseFactory {
            buildings: vec![
                place(BuildingId::ReactorCrucibleExpanded, [0, 0]),
                place(BuildingId::ReactorCrucibleExpanded, [7, 0]),
                place(BuildingId::ReactorCrucibleExpanded, [14, 0]),
            ],
            ..BaseFactory::default()
        },
    );
    let save = RegionSave {
        version: SAVE_FORMAT_VERSION,
        region: RegionId::Wuling,
        warehouse: BTreeMap::new(),
        bases,
        runtime: None,
    };
    let (report, next_save) = save
        .simulate(SimOptions {
            duration_secs: 60,
            warmup_secs: 0,
            power_mode: PowerMode::Strict,
            ..SimOptions::default()
        })
        .expect("断电中止应返回诊断报告");
    assert!(report.terminated_by_blackout, "应触发立即断电中止");
    assert_eq!(report.duration_secs, 0, "断电终止拍不应推进仿真时长");
    assert!(
        next_save.warehouse.is_empty(),
        "断电终止拍不得提前向总仓发放 10 秒地区矿产：{:?}",
        next_save.warehouse
    );

    // 2. 手动关闭的燃烧中热能池不再发电，仍应触发断电中止。
    let mut disabled_bank = place(BuildingId::ThermalBank, [22, 0]);
    disabled_bank.disabled = true;
    let mut bases2 = BTreeMap::new();
    bases2.insert(
        "yinglongguan".to_string(),
        BaseFactory {
            buildings: vec![
                place(BuildingId::ReactorCrucibleExpanded, [0, 0]),
                place(BuildingId::ReactorCrucibleExpanded, [7, 0]),
                place(BuildingId::ReactorCrucibleExpanded, [14, 0]),
                disabled_bank,
            ],
            ..BaseFactory::default()
        },
    );
    let burning_recipe = CATALOG
        .recipes()
        .find(|r| r.buildings.contains(&BuildingId::ThermalBank))
        .expect("应存在热能池发电配方")
        .id;
    let save2 = RegionSave {
        version: SAVE_FORMAT_VERSION,
        region: RegionId::Wuling,
        warehouse: BTreeMap::new(),
        bases: bases2,
        runtime: Some(WorldSnapshot {
            tick: 0,
            power_outage: false,
            consecutive_blackout_ticks: 0,
            rng_state: 0,
            quotas: BTreeMap::new(),
            rebuilding_supply: BTreeMap::new(),
            nodes: Vec::new(),
            devices: vec![DeviceSnapshot {
                zone: "yinglongguan".to_string(),
                kind: BuildingId::ThermalBank,
                pos: [22, 0],
                inputs: Vec::new(),
                outputs: Vec::new(),
                activation: Vec::new(),
                channels: vec![ActiveChannelSnapshot {
                    recipe: burning_recipe,
                    remaining_ticks: 20,
                    outcome_index: None,
                }],
                activation_energy: 0,
                active_environment: None,
                recent_recipes: Vec::new(),
                out_cursor: 0,
                port_cooldowns: Vec::new(),
            }],
        }),
    };
    let (report2, _) = save2
        .simulate(SimOptions {
            duration_secs: 30,
            warmup_secs: 0,
            power_mode: PowerMode::Strict,
            ..SimOptions::default()
        })
        .expect("关闭热能池测试应正常结束");
    assert!(
        report2.terminated_by_blackout,
        "关闭的热能池不应继续发电维持超载电网"
    );
}

/// 校验气体散布机单气种锁定：生效期间不接受不同气体续期，待旧通道耗尽后才可切换新气体。
#[test]
fn environment_emitter_locks_active_environment_until_channels_expire() {
    let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
    let mut emitter = place(BuildingId::GasDispersingUnit, [10, 10]);
    emitter.initial_items.insert(ItemId::Inergen, 1);

    // 管道从暗管出口持续向散布机激活口投送酸气（暗管出口 3×3 放 [5,10] 出于 (7,11)E，散布机 3×3 放 [10,10] 入于 (10,11)W）
    let mut outlet = place(BuildingId::ConduitOutlet, [5, 10]);
    outlet.source = Some(ItemId::Acridgen);
    let pipe = PathSegment {
        dir_in: Direction::West,
        dir_out: Direction::East,
        pts: vec![[8, 11], [9, 11]],
    };

    let factory = BaseFactory {
        buildings: vec![emitter, outlet],
        pipes: vec![pipe],
        ..BaseFactory::default()
    };

    let compiled = aic_sim::compile_region(RegionId::Wuling, &[(base, &factory)])
        .expect("气体散布机测试拓扑编译应成功");
    let mut world = aic_sim::SimWorld::new(
        std::sync::Arc::new(compiled),
        SimOptions {
            power_mode: PowerMode::Infinite,
            stop_on_blackout: false,
            ..SimOptions::default()
        },
    );
    let emitter_idx = world
        .compiled()
        .devices
        .iter()
        .position(|d| d.kind == BuildingId::GasDispersingUnit)
        .expect("应存在气体散布机");

    // 第 1 拍消耗预装惰气激活，持续 20 拍（10s）；激活期间即便管口有酸气也不能覆写环境类型
    world.step();
    assert_eq!(
        world.device_states()[emitter_idx].active_environment,
        Some(aic_data::EnvironmentKind::InertGas),
        "惰气首拍激活后应维持惰气环境"
    );

    for _ in 0..18 {
        world.step();
        assert_eq!(
            world.device_states()[emitter_idx].active_environment,
            Some(aic_data::EnvironmentKind::InertGas),
            "惰气通道尚未到期前不得被酸气覆盖或混入"
        );
    }

    // 推进至旧惰气通道到期后，允许酸气重新进入并切换为酸气环境
    for _ in 0..10 {
        world.step();
    }
    assert_eq!(
        world.device_states()[emitter_idx].active_environment,
        Some(aic_data::EnvironmentKind::AcidGas),
        "惰气通道耗尽后应正常切换为酸气环境"
    );
}

/// 回归测试：默认即按真实 50% 清型×2 / 50% 浊型×2 产出，同种子断点续跑逐拍完全一致。
#[test]
fn stochastic_bright_cuprium_gas_branches_and_checkpoint_determinism() {
    use aic_sim::RegionSave;

    let base = CATALOG.base(RegionId::Wuling, "old_dam").unwrap();
    let mut src_eq_cu = place(BuildingId::ConduitOutlet, [0, 0]);
    src_eq_cu.source = Some(ItemId::EqupriumGas);
    let mut src_eq_xi = place(BuildingId::ConduitOutlet, [0, 3]);
    src_eq_xi.source = Some(ItemId::EquiraniteGas);
    let reactor = place(BuildingId::GasReactor, [4, 0]);
    let mut sink_top = place(BuildingId::ConduitInlet, [10, 0]);
    sink_top.sink = true;
    let mut sink_bot = place(BuildingId::ConduitInlet, [10, 3]);
    sink_bot.sink = true;

    let factory = BaseFactory {
        buildings: vec![src_eq_cu, src_eq_xi, reactor, sink_top, sink_bot],
        pipes: vec![
            PathSegment {
                dir_in: Direction::West,
                dir_out: Direction::East,
                pts: vec![[3, 1]],
            },
            PathSegment {
                dir_in: Direction::West,
                dir_out: Direction::East,
                pts: vec![[3, 4], [3, 3]],
            },
            PathSegment {
                dir_in: Direction::West,
                dir_out: Direction::East,
                pts: vec![[9, 1]],
            },
            PathSegment {
                dir_in: Direction::West,
                dir_out: Direction::East,
                pts: vec![[9, 3], [9, 4]],
            },
        ],
        ..BaseFactory::default()
    };

    let init = RegionSave::from_bases(RegionId::Wuling, &[(base, &factory)]);
    let (rep_full, save_full) = init
        .simulate(SimOptions {
            duration_secs: 600,
            warmup_secs: 0,
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        })
        .expect("随机分支连续仿真应成功");

    // 校验总产出为 60/min 且清/浊两支都实际出现（且不为完全 1:1 恒等）
    let clear = rep_full
        .item_stat(ItemId::CupriumBrightGasClear)
        .map_or(0.0, |s| s.produced_per_min);
    let turbid = rep_full
        .item_stat(ItemId::CupriumBrightGasTurbid)
        .map_or(0.0, |s| s.produced_per_min);
    assert!(
        clear > 15.0 && turbid > 15.0 && (clear + turbid - 60.0).abs() < 1.0,
        "随机分支下清/浊辉铜气合计应接近 60/min：清={clear:.2}, 浊={turbid:.2}"
    );
    assert!(
        (clear - turbid).abs() > 0.01,
        "随机分支 600s 内清/浊产出应存在真实统计波动而非恒定 1:1：清={clear:.2}, 浊={turbid:.2}"
    );

    // 校验分段断点续跑与连续跑完全一致（rng_state 与 outcome_index 无损保存）
    let (_, mid_save) = init
        .simulate(SimOptions {
            duration_secs: 250,
            warmup_secs: 0,
            power_mode: PowerMode::Infinite,
            stochastic_seed: 42,
            ..SimOptions::default()
        })
        .expect("前半段随机仿真应成功");
    let (_, save_resumed) = mid_save
        .simulate(SimOptions {
            duration_secs: 350,
            warmup_secs: 0,
            power_mode: PowerMode::Infinite,
            stochastic_seed: 42,
            ..SimOptions::default()
        })
        .expect("后半段随机续跑应成功");
    assert_eq!(
        save_full.runtime, save_resumed.runtime,
        "带随机种子的分段存档续跑应与连续推进 100% 一致"
    );
}

/// 回归测试：满输出槽（50/50）且产销等速（30/min）时，Phase C 物流后补结算应消除 1 拍假阻塞与掉速。
#[test]
fn full_output_buffer_exact_ratio_machine_has_zero_false_blockage() {
    use aic_sim::save::{
        DeviceSnapshot, RegionSave, SAVE_FORMAT_VERSION, SlotSnapshot, WorldSnapshot,
    };

    let mut u = place(BuildingId::WarehouseUnloader, [5, 5]);
    u.item = Some(ItemId::OriginiumOre); // (6, 5) S
    let r = place(BuildingId::RefiningUnit, [5, 7]); // (6, 7) N 入, (6, 9) S 出
    let l = place(BuildingId::WarehouseLoader, [5, 11]); // (6, 11) N 入
    let factory = BaseFactory {
        buildings: vec![
            u,
            r,
            l,
            place(BuildingId::WarehouseBusSource, [5, 1]),
            place(BuildingId::WarehouseBusSource, [5, 12]),
        ],
        belts: vec![
            path(Direction::North, Direction::South, vec![[6, 6]]),
            path(Direction::North, Direction::South, vec![[6, 10]]),
        ],
        ..BaseFactory::default()
    };

    let save = RegionSave {
        version: SAVE_FORMAT_VERSION,
        region: RegionId::Wuling,
        warehouse: BTreeMap::from([(ItemId::OriginiumOre, 5000)]),
        bases: BTreeMap::from([("yinglongguan".to_string(), factory)]),
        runtime: Some(WorldSnapshot {
            tick: 0,
            power_outage: false,
            consecutive_blackout_ticks: 0,
            rng_state: 0,
            quotas: BTreeMap::new(),
            rebuilding_supply: BTreeMap::new(),
            nodes: Vec::new(),
            devices: vec![DeviceSnapshot {
                zone: "yinglongguan".to_string(),
                kind: BuildingId::RefiningUnit,
                pos: [5, 7],
                inputs: vec![SlotSnapshot {
                    item: ItemId::OriginiumOre,
                    count: 50,
                }],
                outputs: vec![SlotSnapshot {
                    item: ItemId::Origocrust,
                    count: 50,
                }],
                activation: Vec::new(),
                activation_energy: 0,
                active_environment: None,
                channels: Vec::new(),
                recent_recipes: Vec::new(),
                out_cursor: 0,
                port_cooldowns: Vec::new(),
            }],
        }),
    };

    let (report, _) = save
        .simulate(SimOptions {
            duration_secs: 300,
            warmup_secs: 60,
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        })
        .expect("满输出槽等速仿真应成功");
    let stat = report
        .machine_stats
        .iter()
        .find(|m| m.building == BuildingId::RefiningUnit)
        .expect("应存在精炼炉统计");
    assert_eq!(
        stat.avg_blocked_pct, 0.0,
        "等速满槽稳态下精炼炉不应出现任何假输出阻塞"
    );
    let prod = report
        .item_stat(ItemId::Origocrust)
        .map_or(0.0, |s| s.produced_per_min);
    assert!(
        (prod - 30.0).abs() < 0.2,
        "满输出槽等速精炼炉应保持精确 30/min 产出，实测 {prod:.2}/min"
    );
}
