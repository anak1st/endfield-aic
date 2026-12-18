//! 仿真引擎核心机制的独立场景测试。
//!
//! 本测试集通过最小化合成蓝图直接检验引擎自身的核心机制与边界条件：
//! - 静态校验（开关合法性、仓储模式、双层占地与高架管道跨越权限、供电覆盖）；
//! - 十字桥接双通道流向自动推导与互不串料；
//! - 逆拓扑推拉分层下的阻尼优先级（短阻尼优先并在阻塞时自动溢流）；
//! - 协议储存箱 10 秒周期仅上传积压件，以及关闭电源/仓储模式仍允许传送带直通；
//! - 反应池任意固态入料与“输出阻塞通道数 ≥ 2 时自动清槽（1 通道不清槽）”；
//! - 严格电网模式断电即时中止、冷启动热能池自恢复与无限电力模式对比。

mod common;

use std::collections::BTreeMap;

use aic_data::{BuildingId, CATALOG, Direction, ItemId, RegionId};
use aic_sim::{
    BaseFactory, IssueCode, IssueSeverity, PathSegment, PowerMode, SimOptions, factory_validate,
    region_simulate,
};
use common::{assert_clean, assert_issue, assert_no_issue_code, path, place};

/// 校验静态校验器对开关、仓储模式、占地重叠、高架管道跨越权限与供电覆盖的精确判定。
#[test]
fn validate_checks_switches_overlaps_overhead_pipes_and_power_coverage() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();

    // 1. 无开关设施设置 disabled=true 必须报错；支持开关的耗电/发电/环境设备允许关闭。
    for kind in [
        BuildingId::WarehouseUnloader,
        BuildingId::WarehouseLoader,
        BuildingId::ConduitInlet,
        BuildingId::ConduitOutlet,
        BuildingId::BeltSplitter,
    ] {
        let mut b = place(kind, [10, 10]);
        b.disabled = true;
        let report = factory_validate(
            base,
            &BaseFactory {
                buildings: vec![b],
                ..BaseFactory::default()
            },
        )
        .unwrap();
        assert!(!report.is_valid(), "不支持开关的 {:?} 禁用时应报错", kind);
    }

    for kind in [
        BuildingId::RefiningUnit,
        BuildingId::ThermalBank,
        BuildingId::GasDispersingUnit,
        BuildingId::ForgeOfLuminance,
        BuildingId::ForgeOfLuminanceBipolar,
    ] {
        let mut b = place(kind, [10, 10]);
        b.disabled = true;
        let report = factory_validate(
            base,
            &BaseFactory {
                buildings: vec![b],
                ..BaseFactory::default()
            },
        )
        .unwrap();
        assert!(
            report.is_valid(),
            "支持开关的 {:?} 设置 disabled=true 应通过校验：{:?}",
            kind,
            report.errors()
        );
        assert_eq!(report.power_demand, 0, "关闭状态的设备不应计入额定耗电");
    }

    // 2. 非协议储存箱设置 storage_mode=true 必须报错。
    let mut bad_storage = place(BuildingId::RefiningUnit, [10, 10]);
    bad_storage.storage_mode = true;
    let report = factory_validate(
        base,
        &BaseFactory {
            buildings: vec![bad_storage],
            ..BaseFactory::default()
        },
    )
    .unwrap();
    assert!(!report.is_valid(), "非协议储存箱启用仓储模式应报错");

    // 3. 高架管道可跨越地面传送带，但不能跨越普通不可跨越地面建筑（如精炼炉）。
    let ok_overhead = factory_validate(
        base,
        &BaseFactory {
            belts: vec![path(Direction::North, Direction::South, vec![[10, 10]])],
            pipes: vec![path(Direction::West, Direction::East, vec![[10, 10]])],
            ..BaseFactory::default()
        },
    )
    .unwrap();
    assert!(
        ok_overhead.is_valid(),
        "高架管道跨越地面传送带应合法：{:?}",
        ok_overhead.errors()
    );

    let bad_overhead = factory_validate(
        base,
        &BaseFactory {
            buildings: vec![place(BuildingId::RefiningUnit, [10, 10])],
            pipes: vec![path(Direction::West, Direction::East, vec![[11, 11]])],
            ..BaseFactory::default()
        },
    )
    .unwrap();
    assert!(!bad_overhead.is_valid(), "高架管道跨越普通生产建筑应报错");

    // 3.1 碰撞高度范围：管道准入口只占高度 3，可跨越传送带；带支架的管道分流器占 1~3，与传送带冲突。
    let admission_over_belt = factory_validate(
        base,
        &BaseFactory {
            buildings: vec![place(BuildingId::PipeAdmission, [10, 10])],
            belts: vec![path(Direction::West, Direction::East, vec![[10, 10]])],
            ..BaseFactory::default()
        },
    )
    .unwrap();
    assert!(
        admission_over_belt.is_valid(),
        "管道准入口只占高度 3，应可跨越传送带：{:?}",
        admission_over_belt.errors()
    );

    let fitting_over_belt = factory_validate(
        base,
        &BaseFactory {
            buildings: vec![place(BuildingId::PipeSplitter, [10, 10])],
            belts: vec![path(Direction::West, Direction::East, vec![[10, 10]])],
            ..BaseFactory::default()
        },
    )
    .unwrap();
    assert!(
        !fitting_over_belt.is_valid(),
        "带支架的管道分流器占高度 1~3，应与地面传送带冲突"
    );

    // 4. 存在供电桩时，超出供电范围的耗电生产机应报错，而协议储存箱在供电范围外合法（仅停用无线上传）。
    let report_unpowered = factory_validate(
        base,
        &BaseFactory {
            buildings: vec![
                place(BuildingId::RelayTower, [0, 0]),
                place(BuildingId::RefiningUnit, [30, 30]),
            ],
            ..BaseFactory::default()
        },
    )
    .unwrap();
    assert!(!report_unpowered.is_valid(), "供电范围外的耗电生产机应报错");

    let report_stash_unpowered = factory_validate(
        base,
        &BaseFactory {
            buildings: vec![
                place(BuildingId::RelayTower, [0, 0]),
                place(BuildingId::ProtocolStash, [30, 30]),
            ],
            ..BaseFactory::default()
        },
    )
    .unwrap();
    assert!(
        report_stash_unpowered.is_valid(),
        "协议储存箱位于供电范围外应合法：{:?}",
        report_stash_unpowered.errors()
    );
    assert_eq!(report_stash_unpowered.power_demand, 0);
}

/// 校验十字桥接器能够自动推导南北/东西双向流向，并保持两条交叉物流互不串料。
#[test]
fn connector_dual_channel_crossing_keeps_streams_isolated() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();

    // 纵向流（北→南）：源矿从 (10, 6) 取货口经 (10, 7)→(10, 8 桥接)→(10, 9) 送入 (9, 10) 重建供应端口；
    // 横向流（西→东）：赤铜矿从 (6, 8) 旋转取货口（东出）经 (9, 8)→(10, 8 桥接)→(11, 8) 送入 (12, 7) 存货口（西入）。
    let mut unloader_ns = place(BuildingId::WarehouseUnloader, [9, 6]);
    unloader_ns.item = Some(ItemId::OriginiumOre); // 3×1，输出在 (10, 6) South

    let mut unloader_ew = place(BuildingId::WarehouseUnloader, [8, 7]);
    unloader_ew.rot = 270; // 3×1 逆时针 90° -> 1×3，输出原 (1,0) S -> rot 270 -> (0,1) E，即 (8, 8) East
    unloader_ew.item = Some(ItemId::CupriumOre);

    let mut loader_ew = place(BuildingId::WarehouseLoader, [12, 7]);
    loader_ew.rot = 270; // 3×1 rot 270 -> 1×3，输入原 (1,0) N -> rot 270 -> (0,1) W，即 (12, 8) West

    let supply_ns = place(BuildingId::RebuildingSupplyPort, [9, 10]); // 3×3，北输入含 (10, 10) North

    let layout = BaseFactory {
        buildings: vec![
            unloader_ns,
            unloader_ew,
            place(BuildingId::BeltConnector, [10, 8]),
            supply_ns,
            loader_ew,
        ],
        belts: vec![
            path(Direction::North, Direction::South, vec![[10, 7]]),
            path(Direction::North, Direction::South, vec![[10, 9]]),
            path(Direction::West, Direction::East, vec![[9, 8]]),
            path(Direction::West, Direction::East, vec![[11, 8]]),
        ],
        initial_warehouse: BTreeMap::from([(ItemId::OriginiumOre, 500), (ItemId::CupriumOre, 500)]),
        ..BaseFactory::default()
    };

    let report = region_simulate(
        RegionId::Wuling,
        &[(base, &layout)],
        SimOptions {
            duration_secs: 180,
            warmup_secs: 60,
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        },
    )
    .expect("桥接交叉仿真应成功");

    let ori = report.item_stat(ItemId::OriginiumOre).unwrap();
    let cup = report.item_stat(ItemId::CupriumOre).unwrap();
    assert!(
        (ori.rebuilding_per_min - 30.0).abs() < 0.5 && ori.warehouse_in_per_min < 0.1,
        "纵向源矿应全部进入重建供应端口，不应串入横向存货口：{ori:?}"
    );
    assert!(
        (cup.warehouse_in_per_min - 30.0).abs() < 0.5 && cup.rebuilding_per_min < 0.1,
        "横向赤铜矿应全部进入存货口，不应串入纵向重建供应端口：{cup:?}"
    );
}

/// 校验阻尼优先机制：同源两路输出中，直连低阻尼汇流器的路径应独占满流，不泄漏到高阻尼长路径。
#[test]
fn damping_priority_shorter_converger_path_wins_over_longer_belt_path() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();

    // 使用仓储模式协议储存箱作为中继（(10, 5), 3×3，南出口在 (10,7),(11,7),(12,7)）：
    // - 入口 (11,5) 接取货口 (10,3) 经 (11,4) 以 30/min 匀速供给源矿；
    // - 南左口 (10,7) 直连汇流器 (10,8) -> 重建供应端口 (9,9)（阻尼 = 1，直接到目标）；
    // - 南右口 (12,7) 接传送带 (12,8) -> 分流器 (12,9) -> 传送带 (12,10) -> 存货口 (11,11)（阻尼 = 3）。
    // 因汇流路径阻尼 1 < 非汇流路径阻尼 3，30/min 源矿应 100% 优先走左路（重建供应端口），右路为 0。
    let mut unloader = place(BuildingId::WarehouseUnloader, [10, 3]);
    unloader.item = Some(ItemId::OriginiumOre); // 输出 (11, 3) S

    let mut stash = place(BuildingId::ProtocolStash, [10, 5]);
    stash.storage_mode = true; // 关闭无线上传，仅作多出口中继

    let layout = BaseFactory {
        buildings: vec![
            unloader,
            stash,
            place(BuildingId::BeltConverger, [10, 8]),
            place(BuildingId::RebuildingSupplyPort, [8, 9]), // 北口含 (10,9) N，占 x=8..=10
            place(BuildingId::BeltSplitter, [12, 9]),
            place(BuildingId::WarehouseLoader, [11, 11]), // 北口 (12,11) N
        ],
        belts: vec![
            path(Direction::North, Direction::South, vec![[11, 4]]),
            path(Direction::North, Direction::South, vec![[12, 8]]),
            path(Direction::North, Direction::South, vec![[12, 10]]),
        ],
        initial_warehouse: BTreeMap::from([(ItemId::OriginiumOre, 500)]),
        ..BaseFactory::default()
    };

    let report = region_simulate(
        RegionId::Wuling,
        &[(base, &layout)],
        SimOptions {
            duration_secs: 180,
            warmup_secs: 60,
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        },
    )
    .expect("阻尼优先级仿真应成功");

    let ori = report.item_stat(ItemId::OriginiumOre).unwrap();
    assert!(
        (ori.rebuilding_per_min - 30.0).abs() < 0.5 && ori.warehouse_in_per_min < 0.1,
        "低阻尼汇流路径应独占 30/min 物料而不泄漏至高阻尼路径：{ori:?}"
    );
}

/// 校验协议储存箱的两项核心实机机制：
/// 1. 无线开启且下游畅通时，物品直接通过不触发上传；下游堵塞产生积压时按 10s 周期上传总仓；
/// 2. 手动关闭开关（`disabled: true`）后仍允许传送带正常进出直通，但不耗电也不上传。
#[test]
fn protocol_stash_uploads_only_backlog_and_passes_through_when_disabled() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();

    // 场景 A：开启无线上传，但下游畅通直连重建供应端口 -> 物品直通离开，上传入仓应为 0。
    let mut unloader_a = place(BuildingId::WarehouseUnloader, [10, 2]);
    unloader_a.item = Some(ItemId::OriginiumOre);
    let layout_passthrough = BaseFactory {
        buildings: vec![
            unloader_a,
            place(BuildingId::ProtocolStash, [10, 4]),
            place(BuildingId::RebuildingSupplyPort, [10, 8]),
        ],
        belts: vec![
            path(Direction::North, Direction::South, vec![[11, 3]]),
            path(Direction::North, Direction::South, vec![[11, 7]]),
        ],
        initial_warehouse: BTreeMap::from([(ItemId::OriginiumOre, 500)]),
        ..BaseFactory::default()
    };
    let report_a = region_simulate(
        RegionId::Wuling,
        &[(base, &layout_passthrough)],
        SimOptions {
            duration_secs: 180,
            warmup_secs: 60,
            power_mode: PowerMode::Strict, // 5W < 200W 协议核心，严格模式满电
            ..SimOptions::default()
        },
    )
    .unwrap();
    let ori_a = report_a.item_stat(ItemId::OriginiumOre).unwrap();
    assert!(
        (ori_a.rebuilding_per_min - 30.0).abs() < 0.5 && ori_a.warehouse_in_per_min < 0.1,
        "下游畅通时协议储存箱应直通放行而不误上传：{ori_a:?}"
    );

    // 场景 B：开启无线上传且无下游输出（全部积压在箱内）-> 每 10s 上传总仓，速率达 30/min。
    let mut unloader_b = place(BuildingId::WarehouseUnloader, [10, 2]);
    unloader_b.item = Some(ItemId::OriginiumOre);
    let layout_backlog = BaseFactory {
        buildings: vec![unloader_b, place(BuildingId::ProtocolStash, [10, 4])],
        belts: vec![path(Direction::North, Direction::South, vec![[11, 3]])],
        initial_warehouse: BTreeMap::from([(ItemId::OriginiumOre, 500)]),
        ..BaseFactory::default()
    };
    let report_b = region_simulate(
        RegionId::Wuling,
        &[(base, &layout_backlog)],
        SimOptions {
            duration_secs: 180,
            warmup_secs: 60,
            power_mode: PowerMode::Strict,
            ..SimOptions::default()
        },
    )
    .unwrap();
    let ori_b = report_b.item_stat(ItemId::OriginiumOre).unwrap();
    assert!(
        (ori_b.warehouse_in_per_min - 30.0).abs() < 0.5,
        "存在积压时协议储存箱应按 10s 周期稳定上传 30/min：{ori_b:?}"
    );

    // 场景 C：手动关闭电源（disabled=true），依然正常进出传送带直通，且额定耗电为 0W。
    let mut unloader_c = place(BuildingId::WarehouseUnloader, [10, 2]);
    unloader_c.item = Some(ItemId::OriginiumOre);
    let mut disabled_stash = place(BuildingId::ProtocolStash, [10, 4]);
    disabled_stash.disabled = true;
    let layout_disabled = BaseFactory {
        buildings: vec![
            unloader_c,
            disabled_stash,
            place(BuildingId::RebuildingSupplyPort, [10, 8]),
        ],
        belts: vec![
            path(Direction::North, Direction::South, vec![[11, 3]]),
            path(Direction::North, Direction::South, vec![[11, 7]]),
        ],
        initial_warehouse: BTreeMap::from([(ItemId::OriginiumOre, 500)]),
        ..BaseFactory::default()
    };
    let report_c = region_simulate(
        RegionId::Wuling,
        &[(base, &layout_disabled)],
        SimOptions {
            duration_secs: 180,
            warmup_secs: 60,
            power_mode: PowerMode::Strict,
            ..SimOptions::default()
        },
    )
    .unwrap();
    assert_eq!(report_c.power_demand, 0, "关闭状态的协议储存箱应 0W 耗电");
    let ori_c = report_c.item_stat(ItemId::OriginiumOre).unwrap();
    assert!(
        (ori_c.rebuilding_per_min - 30.0).abs() < 0.5 && ori_c.warehouse_in_per_min < 0.1,
        "关闭状态的协议储存箱仍应允许传送带正常进出直通：{ori_c:?}"
    );
}

/// 校验扩容反应池的通用机制：
/// - 传送带输入口允许任意固态物品进入共享槽；
/// - 仅 1 个输出阻塞通道时不触发清槽；达到 2 个输出阻塞通道时自动清空缓冲槽。
#[test]
fn reactor_accepts_any_solid_and_clears_only_when_two_channels_blocked() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();

    // 构造一个供清水 + 任意非配方固态物（原矿）+ 1 或 2 种液化粉末的扩容反应池（位于 (10, 10), 6×5）：
    // - 西管口 (10, 11) W 接清水暗管出口 (6, 10)（出口在 (8, 11) E）经管道 (9, 11)；
    // - 北带口 1 (11, 10) N 接非配方固态物（赤铜矿）取货口；
    // - 北带口 2 (12, 10) N 接芽针粉末取货口（与清水产出芽针溶液，无出口很快阻塞形成第 1 条阻塞通道）；
    // - 北带口 3 (13, 10) N 可选接锦草粉末取货口（与清水产出锦草溶液，形成第 2 条阻塞通道）。
    let run_reactor_case = |with_second_powder: bool, auto_clear: bool| {
        let mut water_src = place(BuildingId::ConduitOutlet, [6, 10]);
        water_src.source = Some(ItemId::WaterClean);

        let mut u_solid = place(BuildingId::WarehouseUnloader, [8, 6]);
        u_solid.item = Some(ItemId::CupriumOre); // 输出 (9, 6) S -> 经 (9,7)->(11,7)->(11,9) 进 (11,10) N

        let mut u_yazhen = place(BuildingId::WarehouseUnloader, [11, 5]);
        u_yazhen.item = Some(ItemId::YazhenPowder); // 输出 (12, 5) S -> 经 (12,6)->(12,9) 进 (12,10) N

        let mut reactor = place(BuildingId::ReactorCrucibleExpanded, [10, 10]);
        reactor.auto_clear = auto_clear;
        let mut buildings = vec![reactor, water_src, u_solid, u_yazhen];
        let mut belts = vec![
            path(
                Direction::North,
                Direction::South,
                vec![[9, 7], [11, 7], [11, 9]],
            ),
            path(Direction::North, Direction::South, vec![[12, 6], [12, 9]]),
        ];
        let mut init_wh =
            BTreeMap::from([(ItemId::CupriumOre, 2000), (ItemId::YazhenPowder, 2000)]);

        if with_second_powder {
            let mut u_jincao = place(BuildingId::WarehouseUnloader, [14, 6]);
            u_jincao.item = Some(ItemId::JincaoPowder); // 输出 (15, 6) S -> 经 (15,7)->(13,7)->(13,9) 进 (13,10) N
            buildings.push(u_jincao);
            belts.push(path(
                Direction::North,
                Direction::South,
                vec![[15, 7], [13, 7], [13, 9]],
            ));
            init_wh.insert(ItemId::JincaoPowder, 2000);
        }

        let layout = BaseFactory {
            buildings,
            belts,
            pipes: vec![path(Direction::West, Direction::East, vec![[9, 11]])],
            initial_warehouse: init_wh,
            ..BaseFactory::default()
        };

        region_simulate(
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
    let strict_fail = region_simulate(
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

    let inf_ok = region_simulate(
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
    let mut fuel_unloader = place(BuildingId::WarehouseUnloader, [22, 0]);
    fuel_unloader.item = Some(ItemId::BatteryWulingSc); // (23, 0) S
    let recoverable = BaseFactory {
        buildings: vec![
            place(BuildingId::ReactorCrucibleExpanded, [0, 0]),
            place(BuildingId::ReactorCrucibleExpanded, [7, 0]),
            place(BuildingId::ReactorCrucibleExpanded, [14, 0]),
            fuel_unloader,
            place(BuildingId::ThermalBank, [23, 2]), // 北口 (23, 2) N
        ],
        belts: vec![path(Direction::North, Direction::South, vec![[23, 1]])],
        initial_warehouse: BTreeMap::from([(ItemId::BatteryWulingSc, 50)]),
        ..BaseFactory::default()
    };
    let strict_ok = region_simulate(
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
        strict_ok.blackout_secs, 0,
        "预热后的稳态窗口应保持 0 秒断电"
    );
    assert!(
        (strict_ok.avg_power_generation - 3400.0).abs() < 50.0,
        "稳态发电应为 200W 核心 + 3200W 中容武陵电池 = 3400W，实测 {:.0}W",
        strict_ok.avg_power_generation
    );
}

/// 校验协议核心通过 `PortTag` 分口出货并将输入端口来料直存入地区共享总仓。
#[test]
fn protocol_core_port_io_reads_and_writes_shared_warehouse() {
    let base = CATALOG.base(RegionId::ValleyIv, "hub").unwrap();

    // 协议核心置于 (2, 2)：
    // - 东侧第 1 路输出口 E1 位于 (10, 3) E，配置出货紫晶矿
    // - 经精炼炉 (12, 2)（北 3 入 / 南 3 出，旋转 90° 后西 3 出 / 东 3 入；旋转 270° 后西 3 入 / 东 3 出）
    //   这里使用不旋转精炼炉 (11, 5) 北入 (12, 5) N、南出 (12, 7) S，再绕回协议核心南侧输入口 (9, 10) S
    let mut core = place(BuildingId::ProtocolCore, [2, 2]);
    core.outputs.insert("e1".to_string(), ItemId::AmethystOre);
    let mut furnace = place(BuildingId::RefiningUnit, [11, 5]);
    furnace.rot = 0;

    let layout = BaseFactory {
        buildings: vec![core, furnace],
        belts: vec![
            // 协议核心 E1 (10, 3) E -> (11, 3) -> (12, 3) -> (12, 4) -> 精炼炉北口 (12, 5) N
            path(
                Direction::West,
                Direction::South,
                vec![[11, 3], [12, 3], [12, 4]],
            ),
            // 精炼炉南口 (12, 7) S -> (12, 8) -> (12, 11) -> (9, 11) -> 协议核心南口 (9, 10) S
            path(
                Direction::North,
                Direction::North,
                vec![[12, 8], [12, 11], [9, 11]],
            ),
        ],
        initial_warehouse: BTreeMap::from([(ItemId::AmethystOre, 500)]),
        ..BaseFactory::default()
    };

    let v = factory_validate(base, &layout).unwrap();
    assert_clean(&v, "协议核心蓝图应通过校验且无悬空端口告警");

    let report = region_simulate(
        RegionId::ValleyIv,
        &[(base, &layout)],
        SimOptions {
            duration_secs: 600,
            warmup_secs: 120,
            ..SimOptions::default()
        },
    )
    .unwrap();

    let fiber = report
        .item_stat(ItemId::AmethystFiber)
        .expect("应统计紫晶纤维入仓产出");
    assert!(
        (fiber.produced_per_min - 30.0).abs() < 0.2
            && (fiber.net_warehouse_per_min - 30.0).abs() < 0.2,
        "协议核心 E1 出料并由南口回收应达 30/min 满速：产出={:.2}，净入仓={:.2}",
        fiber.produced_per_min,
        fiber.net_warehouse_per_min
    );
}

/// 校验未配置物品的仓库取货口处于合法空置态：静态校验通过且仿真期间不出货。
#[test]
fn unconfigured_warehouse_unloader_stays_idle_without_default_item() {
    let base = CATALOG.base(RegionId::ValleyIv, "pass").unwrap();
    // 贴合北侧固定存取线，但不设置 item（空置态），接两段首尾直连传送带至粉碎机北口
    let layout = BaseFactory {
        buildings: vec![
            place(BuildingId::WarehouseUnloader, [10, 0]), // (11, 0) S
            place(BuildingId::ShreddingUnit, [10, 4]),     // 北输入 (10..=12, 4) N
        ],
        belts: vec![
            // 两段首尾直连传送带，顺带验证静态校验与编译器对连续路径段首尾互认的一致性
            path(Direction::North, Direction::South, vec![[11, 1], [11, 2]]),
            path(Direction::North, Direction::South, vec![[11, 3]]),
        ],
        initial_warehouse: BTreeMap::from([(ItemId::OriginiumOre, 500)]),
        ..BaseFactory::default()
    };

    let v = factory_validate(base, &layout).unwrap();
    assert_clean(&v, "空置取货口应合法且首尾直连传送带不产生悬空端口告警");

    let report = region_simulate(
        RegionId::ValleyIv,
        &[(base, &layout)],
        SimOptions {
            duration_secs: 120,
            warmup_secs: 30,
            ..SimOptions::default()
        },
    )
    .unwrap();
    let ore_cons = report
        .item_stat(ItemId::OriginiumOre)
        .map_or(0.0, |s| s.consumed_per_min);
    let powder_prod = report
        .item_stat(ItemId::OriginiumPowder)
        .map_or(0.0, |s| s.produced_per_min);
    assert_eq!(ore_cons, 0.0, "未配置物品的取货口不应静默出货源矿");
    assert_eq!(powder_prod, 0.0, "下游粉碎机不应收到空置取货口的任何来料");
}

/// 校验端口槽位白名单、字段与原型兼容性以及地区/基地存取线与管道硬规则。
#[test]
fn validate_enforces_port_slots_field_roles_and_region_bus_rules() {
    // 1. 端口槽位错配与不支持字段拦截
    let wuling = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();
    let mut bad_core = place(BuildingId::ProtocolCore, [0, 0]);
    bad_core
        .outputs
        .insert("fluid_a".to_string(), ItemId::OriginiumOre);
    let mut bad_reactor = place(BuildingId::ReactorCrucible, [12, 0]);
    bad_reactor
        .outputs
        .insert("e1".to_string(), ItemId::WaterClean);
    bad_reactor.auto_clear = true;
    let mut bad_furnace = place(BuildingId::RefiningUnit, [20, 0]);
    bad_furnace.item = Some(ItemId::OriginiumOre);
    bad_furnace.sink = true;

    let v1 = factory_validate(
        wuling,
        &BaseFactory {
            buildings: vec![bad_core, bad_reactor, bad_furnace],
            ..BaseFactory::default()
        },
    )
    .unwrap();
    assert_issue(
        &v1,
        IssueSeverity::Error,
        IssueCode::Config,
        [0, 0],
        "不存在可配置输出口「fluid_a」",
        "协议核心误填反应池槽位应报错",
    );
    assert_issue(
        &v1,
        IssueSeverity::Error,
        IssueCode::Config,
        [12, 0],
        "不存在可配置输出口「e1」",
        "反应池误填核心槽位应报错",
    );
    assert_issue(
        &v1,
        IssueSeverity::Error,
        IssueCode::Config,
        [12, 0],
        "不支持复数配方阻塞自动清槽开关",
        "普通反应池开启 auto_clear 开关应报错",
    );
    assert_issue(
        &v1,
        IssueSeverity::Error,
        IssueCode::Config,
        [20, 0],
        "不支持物品配置",
        "精炼炉误填 item 应报错",
    );
    assert_issue(
        &v1,
        IssueSeverity::Error,
        IssueCode::Config,
        [20, 0],
        "不支持外部排放配置",
        "精炼炉误填 sink 应报错",
    );

    // 2. 四号谷地：禁止管道、禁止自建存取线、取货口须贴合北/西固定存取线
    let valley = CATALOG.base(RegionId::ValleyIv, "pass").unwrap();
    let v2 = factory_validate(
        valley,
        &BaseFactory {
            buildings: vec![
                place(BuildingId::WarehouseUnloader, [10, 10]), // 未贴合北侧边界
                place(BuildingId::WarehouseBusSource, [0, 10]), // 禁止自建源桩
                place(BuildingId::PipeSplitter, [20, 10]),      // 地区不支持管道
            ],
            pipes: vec![path(Direction::West, Direction::East, vec![[21, 10]])],
            ..BaseFactory::default()
        },
    )
    .unwrap();
    assert_issue(
        &v2,
        IssueSeverity::Error,
        IssueCode::Port,
        [10, 10],
        "未贴合并朝内对接基地固定存取线边界",
        "四号谷地悬空取货口应报错",
    );
    assert_issue(
        &v2,
        IssueSeverity::Error,
        IssueCode::Config,
        [0, 10],
        "固定外沿存取线基地禁止摆放",
        "四号谷地自建源桩应报错",
    );
    assert_issue(
        &v2,
        IssueSeverity::Error,
        IssueCode::Config,
        [20, 10],
        "不支持管道物流",
        "四号谷地铺设管道应报错",
    );

    // 3. 武陵自建存取线：断链基段与未贴合取货口均应报错
    let v3 = factory_validate(
        wuling,
        &BaseFactory {
            buildings: vec![
                place(BuildingId::WarehouseBusSource, [0, 0]),
                place(BuildingId::WarehouseBusSource, [0, 10]),
                place(BuildingId::WarehouseBusSource, [0, 20]),
                place(BuildingId::WarehouseBusSegment, [10, 0]), // 与源桩断开
                place(BuildingId::WarehouseUnloader, [20, 20]),  // 未贴合任何存取线
            ],
            ..BaseFactory::default()
        },
    )
    .unwrap();
    assert_issue(
        &v3,
        IssueSeverity::Error,
        IssueCode::Path,
        [10, 0],
        "未与任何存取线源桩连通",
        "断开的存取线基段应报错",
    );
    assert_issue(
        &v3,
        IssueSeverity::Error,
        IssueCode::Path,
        [20, 20],
        "未贴合已连通的仓库存取线",
        "未贴合存取线的取货口应报错",
    );
    assert_no_issue_code(&v3, IssueCode::Limit, "存取线组件数量不应纳入仿真上限校验");
}

/// 回归测试：储液罐/储气罐存档恢复保留液/气内容并拒绝错误物态；暗管恢复按实机规则保留 1 种、上限 500 缓存。
#[test]
fn tank_and_conduit_save_roundtrip_preserves_matter_and_conduit_cap() {
    use aic_data::ItemMatter;
    use aic_sim::save::{
        DeviceSnapshot, RegionSave, SAVE_FORMAT_VERSION, SlotSnapshot, WorldSnapshot,
    };

    let liquid = CATALOG
        .items()
        .find(|it| it.matter() == ItemMatter::Liquid)
        .expect("应存在液态物品")
        .id;
    let gas = CATALOG
        .items()
        .find(|it| it.matter() == ItemMatter::Gas)
        .expect("应存在气态物品")
        .id;

    let mut bases = BTreeMap::new();
    bases.insert(
        "yinglongguan".to_string(),
        BaseFactory {
            buildings: vec![
                place(BuildingId::TankLiquid, [0, 0]),
                place(BuildingId::TankGas, [6, 0]),
                place(BuildingId::ConduitInlet, [12, 0]),
            ],
            ..BaseFactory::default()
        },
    );

    let runtime = WorldSnapshot {
        tick: 10,
        power_outage: false,
        consecutive_blackout_ticks: 0,
        rng_state: 0,
        quotas: BTreeMap::new(),
        nodes: Vec::new(),
        devices: vec![
            DeviceSnapshot {
                zone: "yinglongguan".to_string(),
                kind: BuildingId::TankLiquid,
                pos: [0, 0],
                inputs: vec![
                    SlotSnapshot {
                        item: liquid,
                        count: 120,
                    },
                    SlotSnapshot {
                        item: gas,
                        count: 10,
                    },
                ],
                outputs: Vec::new(),
                activation: Vec::new(),
                channels: Vec::new(),
                activation_energy: 0,
                active_environment: None,
                last_recipe: None,
                out_cursor: 0,
                port_cooldowns: Vec::new(),
            },
            DeviceSnapshot {
                zone: "yinglongguan".to_string(),
                kind: BuildingId::TankGas,
                pos: [6, 0],
                inputs: vec![SlotSnapshot {
                    item: gas,
                    count: 80,
                }],
                outputs: Vec::new(),
                activation: Vec::new(),
                channels: Vec::new(),
                activation_energy: 0,
                active_environment: None,
                last_recipe: None,
                out_cursor: 0,
                port_cooldowns: Vec::new(),
            },
            DeviceSnapshot {
                zone: "yinglongguan".to_string(),
                kind: BuildingId::ConduitInlet,
                pos: [12, 0],
                inputs: vec![
                    SlotSnapshot {
                        item: liquid,
                        count: 350,
                    },
                    SlotSnapshot {
                        item: gas,
                        count: 20,
                    },
                ],
                outputs: Vec::new(),
                activation: Vec::new(),
                channels: Vec::new(),
                activation_energy: 0,
                active_environment: None,
                last_recipe: None,
                out_cursor: 0,
                port_cooldowns: Vec::new(),
            },
        ],
    };

    let save = RegionSave {
        version: SAVE_FORMAT_VERSION,
        region: RegionId::Wuling,
        warehouse: BTreeMap::new(),
        bases,
        runtime: Some(runtime),
    };

    let (_report, next_save) = save
        .simulate(SimOptions {
            duration_secs: 1,
            warmup_secs: 0,
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        })
        .expect("含储罐与暗管快照的存档应可正常续跑");

    let snap = next_save.runtime.expect("续跑后应产出新快照");
    let liquid_tank = snap
        .devices
        .iter()
        .find(|d| d.kind == BuildingId::TankLiquid)
        .expect("应保留储液罐运行态");
    assert_eq!(
        liquid_tank.inputs,
        vec![SlotSnapshot {
            item: liquid,
            count: 120
        }],
        "储液罐应完整保留液态物品并丢弃非法混入的气态物品"
    );

    let gas_tank = snap
        .devices
        .iter()
        .find(|d| d.kind == BuildingId::TankGas)
        .expect("应保留储气罐运行态");
    assert_eq!(
        gas_tank.inputs,
        vec![SlotSnapshot {
            item: gas,
            count: 80
        }],
        "储气罐应完整保留气态物品"
    );

    let conduit = snap
        .devices
        .iter()
        .find(|d| d.kind == BuildingId::ConduitInlet)
        .expect("应保留暗管运行态");
    assert_eq!(
        conduit.inputs,
        vec![SlotSnapshot {
            item: liquid,
            count: 350
        }],
        "暗管恢复应保留单种流体且支持 500 容量，丢弃超出单槽限制的第 2 种流体"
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
                last_recipe: None,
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

/// 回归测试：暗管出口已被另一种流体占位时不扣除入口流体，避免静默丢料。
#[test]
fn conduit_transfer_does_not_drop_items_when_outlet_slots_full() {
    use aic_sim::save::{
        DeviceSnapshot, RegionSave, SAVE_FORMAT_VERSION, SlotSnapshot, WorldSnapshot,
    };

    let mut bases = BTreeMap::new();
    bases.insert(
        "yinglongguan".to_string(),
        BaseFactory {
            buildings: vec![
                place(BuildingId::ConduitInlet, [0, 0]),
                place(BuildingId::ConduitOutlet, [4, 0]),
            ],
            conduits: vec![[[0, 0], [4, 0]]],
            ..BaseFactory::default()
        },
    );
    let fluids: Vec<ItemId> = CATALOG
        .items()
        .filter(|it| {
            matches!(
                it.matter(),
                aic_data::ItemMatter::Liquid | aic_data::ItemMatter::Gas
            )
        })
        .take(2)
        .map(|it| it.id)
        .collect();
    assert!(fluids.len() >= 2, "目录应至少有 2 种非固态物品");
    let (fluid_a, fluid_b) = (fluids[0], fluids[1]);

    let save = RegionSave {
        version: SAVE_FORMAT_VERSION,
        region: RegionId::Wuling,
        warehouse: BTreeMap::new(),
        bases,
        runtime: Some(WorldSnapshot {
            tick: 0,
            power_outage: false,
            consecutive_blackout_ticks: 0,
            rng_state: 0,
            quotas: BTreeMap::new(),
            nodes: Vec::new(),
            devices: vec![
                DeviceSnapshot {
                    zone: "yinglongguan".to_string(),
                    kind: BuildingId::ConduitInlet,
                    pos: [0, 0],
                    inputs: vec![SlotSnapshot {
                        item: fluid_b,
                        count: 5,
                    }],
                    outputs: Vec::new(),
                    activation: Vec::new(),
                    channels: Vec::new(),
                    activation_energy: 0,
                    active_environment: None,
                    last_recipe: None,
                    out_cursor: 0,
                    port_cooldowns: Vec::new(),
                },
                DeviceSnapshot {
                    zone: "yinglongguan".to_string(),
                    kind: BuildingId::ConduitOutlet,
                    pos: [4, 0],
                    inputs: vec![SlotSnapshot {
                        item: fluid_a,
                        count: 10,
                    }],
                    outputs: Vec::new(),
                    activation: Vec::new(),
                    channels: Vec::new(),
                    activation_energy: 0,
                    active_environment: None,
                    last_recipe: None,
                    out_cursor: 0,
                    port_cooldowns: Vec::new(),
                },
            ],
        }),
    };

    let (_report, next_save) = save
        .simulate(SimOptions {
            duration_secs: 2,
            warmup_secs: 0,
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        })
        .expect("暗管出口占位仿真应正常完成");

    let snap = next_save.runtime.unwrap();
    let inlet = snap
        .devices
        .iter()
        .find(|d| d.kind == BuildingId::ConduitInlet)
        .unwrap();
    assert_eq!(
        inlet.inputs,
        vec![SlotSnapshot {
            item: fluid_b,
            count: 5
        }],
        "暗管出口已被另一种流体占用单槽时，入口流体应完整保留而非静默丢弃"
    );
}

/// 回归测试：激活消耗随上游供应达到 6～30/min——不限速时最高消耗 30/min，加 6/min 准入口后精确控在 6/min。
#[test]
fn activation_port_burns_30_per_min_unthrottled_and_6_per_min_throttled() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();

    // 场景 A：外部酸气直接经暗管出口送入气体散布机（不经 6/min 限流）
    let mut outlet_unthrottled = place(BuildingId::ConduitOutlet, [0, 0]);
    outlet_unthrottled.source = Some(ItemId::Acridgen);
    let disperser = place(BuildingId::GasDispersingUnit, [4, 0]);
    let factory_unthrottled = BaseFactory {
        buildings: vec![outlet_unthrottled, disperser.clone()],
        pipes: vec![PathSegment {
            dir_in: Direction::West,
            dir_out: Direction::East,
            pts: vec![[3, 1]],
        }],
        ..BaseFactory::default()
    };
    let report_unthrottled = region_simulate(
        RegionId::Wuling,
        &[(base, &factory_unthrottled)],
        SimOptions {
            duration_secs: 600,
            warmup_secs: 120,
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        },
    )
    .expect("无限流激活口仿真应成功");
    let unthrottled_cons = report_unthrottled
        .item_stat(ItemId::Acridgen)
        .map_or(0.0, |s| s.consumed_per_min);
    assert!(
        (unthrottled_cons - 30.0).abs() < 0.2,
        "不限速的激活口应达到 30/min 消耗上限，实测 {unthrottled_cons:.2}/min"
    );

    // 场景 B：在管道中串入 6/min 管道准入口，消耗精确控制在 6/min
    let mut outlet_throttled = place(BuildingId::ConduitOutlet, [0, 0]);
    outlet_throttled.source = Some(ItemId::Acridgen);
    let mut limiter = place(BuildingId::PipeAdmission, [3, 1]);
    limiter.rot = 270; // 270° 旋转使西侧进料、东侧出料
    limiter.item = Some(ItemId::Acridgen);
    limiter.rate = Some(6);
    let factory_throttled = BaseFactory {
        buildings: vec![outlet_throttled, limiter, disperser],
        ..BaseFactory::default()
    };
    let report_throttled = region_simulate(
        RegionId::Wuling,
        &[(base, &factory_throttled)],
        SimOptions {
            duration_secs: 600,
            warmup_secs: 120,
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        },
    )
    .expect("6/min 限流激活口仿真应成功");
    let throttled_cons = report_throttled
        .item_stat(ItemId::Acridgen)
        .map_or(0.0, |s| s.consumed_per_min);
    assert!(
        (throttled_cons - 6.0).abs() < 0.2,
        "接入 6/min 管道准入口后激活口应精确消耗 6/min，实测 {throttled_cons:.2}/min"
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

/// 校验空白开局地区存档自动居中放置协议核心，能直接通过静态校验、编译并推进出地区自然资源。
#[test]
fn blank_region_save_compiles_and_steps_for_both_regions() {
    for region in [RegionId::ValleyIv, RegionId::Wuling] {
        let save = aic_sim::RegionSave::new_blank_region(region);
        let reports = save.validate().expect("空白地区存档校验不应异常");
        assert_eq!(
            reports.len(),
            CATALOG.region(region).bases.len(),
            "空白开局存档应包含地区全部基地"
        );
        assert!(
            reports.iter().all(|r| r.is_valid()),
            "空白开局存档全部基地应无阻塞性静态错误"
        );

        let mut world = save
            .into_world(SimOptions {
                stop_on_blackout: false,
                ..SimOptions::default()
            })
            .expect("空白开局存档应能直接编译为 SimWorld");

        // 推进 20 拍（10 秒），地区有限矿机应向共享总仓入库源矿
        for _ in 0..20 {
            assert!(world.step(), "空白地区开局推进不应中止");
        }
        assert_eq!(world.tick(), 20);
        assert!(
            world.warehouse()[ItemId::OriginiumOre.index()] > 0,
            "空白开局 10 秒后地区矿机应自动注入源矿至总仓"
        );
    }
}

/// 校验实时会话模式（`stop_on_blackout = false`）下欠电保持断电停机，但世界拍号持续推进不中断。
#[test]
fn realtime_session_mode_keeps_stepping_during_power_outage() {
    // 3 台扩容反应池（300W > 200W 协议核心基础供电）且无热能池，制造必欠电场景
    let buildings = vec![
        place(BuildingId::ReactorCrucibleExpanded, [0, 0]),
        place(BuildingId::ReactorCrucibleExpanded, [7, 0]),
        place(BuildingId::ReactorCrucibleExpanded, [14, 0]),
    ];

    let mut bases = BTreeMap::new();
    bases.insert(
        "city".to_string(),
        BaseFactory {
            buildings,
            ..BaseFactory::default()
        },
    );
    let save = aic_sim::RegionSave {
        version: aic_sim::SAVE_FORMAT_VERSION,
        region: RegionId::Wuling,
        warehouse: BTreeMap::new(),
        bases,
        runtime: None,
    };

    // 批处理默认 stop_on_blackout = true：第 1 拍即中止
    let mut batch_world = save
        .into_world(SimOptions::default())
        .expect("批处理世界编译应成功");
    assert!(
        !batch_world.step(),
        "批处理模式无热能池且欠电时应立即中止仿真"
    );

    // 实时会话 stop_on_blackout = false：保持断电状态但持续推进
    let mut live_world = save
        .into_world(SimOptions {
            stop_on_blackout: false,
            ..SimOptions::default()
        })
        .expect("实时会话世界编译应成功");
    for _ in 0..10 {
        assert!(live_world.step(), "实时会话模式下欠电不应中止世界时间推进");
    }
    assert_eq!(live_world.tick(), 10);
    assert!(live_world.power_outage(), "欠电时仍应准确置位断电状态");
    assert!(!live_world.terminated_by_blackout());
}

/// 校验存档原子落盘后目标文件完整可读，且同目录不残留临时文件。
#[test]
fn save_to_file_uses_atomic_replace_without_leaving_temp_files() {
    let dir = std::env::temp_dir().join(format!(
        "aic-sim-atomic-save-{}-{}",
        std::process::id(),
        line!()
    ));
    std::fs::create_dir_all(&dir).expect("创建临时测试目录失败");
    let path = dir.join("region_save.json");

    let save = aic_sim::RegionSave::new_blank_region(RegionId::Wuling);
    save.save_to_file(&path).expect("原子写入存档应成功");

    let reloaded = aic_sim::RegionSave::from_file(&path).expect("回读存档应成功");
    assert_eq!(reloaded.region, RegionId::Wuling);
    assert_eq!(reloaded.bases.len(), save.bases.len());

    let leftover_tmp: Vec<_> = std::fs::read_dir(&dir)
        .expect("读取测试目录失败")
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
        .collect();
    assert!(
        leftover_tmp.is_empty(),
        "原子替换完成后目录内不应残留临时文件"
    );

    std::fs::remove_dir_all(&dir).ok();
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

    let compiled = aic_sim::region_compile(RegionId::Wuling, &[(base, &factory)])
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

/// 校验储液罐/储气罐的 `initial_items` 物态约束在静态校验与初始化世界保持一致，且拒绝高版本存档与极端坐标溢出。
#[test]
fn initial_items_matter_validation_overflow_guard_and_save_version_check() {
    let wuling_city = CATALOG.base(RegionId::Wuling, "city").unwrap();

    let mut liquid_tank_with_gas = place(BuildingId::TankLiquid, [6, 6]);
    liquid_tank_with_gas
        .initial_items
        .insert(ItemId::Inergen, 10);
    let mut gas_tank_with_liquid = place(BuildingId::TankGas, [10, 6]);
    gas_tank_with_liquid
        .initial_items
        .insert(ItemId::WaterClean, 10);

    let factory = BaseFactory {
        buildings: vec![liquid_tank_with_gas, gas_tank_with_liquid],
        ..BaseFactory::default()
    };

    let report = factory_validate(wuling_city, &factory).expect("静态校验调用应成功");
    assert!(
        report
            .issues
            .iter()
            .any(|e| e.message.contains("仅允许预装液态物品")),
        "储液罐预装气体应被静态校验报错：{:?}",
        report.issues
    );
    assert!(
        report
            .issues
            .iter()
            .any(|e| e.message.contains("仅允许预装气态物品")),
        "储气罐预装液体应被静态校验报错：{:?}",
        report.issues
    );

    // Machine / ThermalGenerator / EnvironmentEmitter / Reactor 同样走统一 initial_items 接收契约
    let mut bad_machine = place(BuildingId::RefiningUnit, [20, 6]);
    bad_machine.initial_items.insert(ItemId::WaterClean, 5);
    let mut bad_thermal = place(BuildingId::ThermalBank, [26, 6]);
    bad_thermal.initial_items.insert(ItemId::AmethystOre, 5);
    let mut bad_emitter = place(BuildingId::GasDispersingUnit, [32, 6]);
    bad_emitter.initial_items.insert(ItemId::OriginiumOre, 5);
    let mut bad_reactor = place(BuildingId::ReactorCrucible, [40, 6]);
    bad_reactor.initial_items.insert(ItemId::Inergen, 5);
    let contract_factory = BaseFactory {
        buildings: vec![bad_machine, bad_thermal, bad_emitter, bad_reactor],
        ..BaseFactory::default()
    };
    let contract_report =
        factory_validate(wuling_city, &contract_factory).expect("统一预装契约校验不应返回 Err");
    assert!(
        contract_report
            .issues
            .iter()
            .any(|e| e.message.contains("不接收预装原料")),
        "精炼炉预装清水应被静态校验报错：{:?}",
        contract_report.issues
    );
    assert!(
        contract_report
            .issues
            .iter()
            .any(|e| e.message.contains("仅允许预装合法燃料")),
        "热能池预装非燃料应被静态校验报错：{:?}",
        contract_report.issues
    );
    assert!(
        contract_report
            .issues
            .iter()
            .any(|e| e.message.contains("不接收预装环境气体")),
        "气体散布机预装固态矿石应被静态校验报错：{:?}",
        contract_report.issues
    );
    assert!(
        contract_report
            .issues
            .iter()
            .any(|e| e.message.contains("不接收预装流体/气体")),
        "反应池预装非法气体应被静态校验报错：{:?}",
        contract_report.issues
    );

    // 编译入口默认执行静态校验，应直接拦截非法预装物料
    assert!(
        aic_sim::region_compile(RegionId::Wuling, &[(wuling_city, &factory)]).is_err(),
        "非法预装物态的工厂在 region_compile 阶段即应被拒绝"
    );

    // 即使绕过静态校验向已编译设备注入非法 initial_items，SimWorld::new 也必须过滤，与读档恢复保持一致
    let clean_factory = BaseFactory {
        buildings: vec![
            place(BuildingId::TankLiquid, [6, 6]),
            place(BuildingId::TankGas, [10, 6]),
        ],
        ..BaseFactory::default()
    };
    let mut compiled = aic_sim::region_compile(RegionId::Wuling, &[(wuling_city, &clean_factory)])
        .expect("合法空储罐编译应成功");
    for dev in &mut compiled.devices {
        match dev.kind {
            BuildingId::TankLiquid => dev.initial_items.push((ItemId::Inergen, 10)),
            BuildingId::TankGas => dev.initial_items.push((ItemId::WaterClean, 10)),
            _ => {}
        }
    }
    let world = aic_sim::SimWorld::new(std::sync::Arc::new(compiled), SimOptions::default());
    for st in world.device_states() {
        assert!(
            st.inputs.slots.is_empty(),
            "初始化世界不应装入不符合储罐物态约束的预装物料"
        );
    }

    // 极端坐标 u16::MAX 的自建存取线校验不应发生 u16 溢出 panic
    let valley_hub = CATALOG.base(RegionId::ValleyIv, "hub").unwrap();
    let extreme_factory = BaseFactory {
        buildings: vec![
            place(BuildingId::WarehouseBusSegment, [u16::MAX, u16::MAX]),
            place(BuildingId::WarehouseUnloader, [u16::MAX, u16::MAX]),
        ],
        ..BaseFactory::default()
    };
    let extreme_report =
        factory_validate(valley_hub, &extreme_factory).expect("极端坐标静态校验应平稳返回报告");
    assert!(
        !extreme_report.errors().is_empty(),
        "越界极端坐标应平稳报错而不 panic"
    );

    // 地区存档格式版本号超过当前支持上限时应明确报错
    let bad_ver_json = r#"{"version":999,"region":"wuling","bases":{}}"#;
    let err = aic_sim::RegionSave::from_json_str(bad_ver_json, std::path::Path::new("bad.json"))
        .expect_err("不支持的未来存档版本必须报错");
    assert!(
        matches!(
            err,
            aic_sim::SimError::UnsupportedSaveVersion { found: 999, .. }
        ),
        "应返回 UnsupportedSaveVersion 错误，实际：{err:?}"
    );
}

#[test]
fn machine_mode_slot_limits_and_thermal_bank_single_fuel_slot() {
    let wuling_city = CATALOG.base(RegionId::Wuling, "city").unwrap();

    let mut refining_normal = place(BuildingId::RefiningUnit, [6, 6]);
    refining_normal.mode = Some(aic_data::BuildingMode::Normal);
    let mut refining_liquid = place(BuildingId::RefiningUnit, [12, 6]);
    refining_liquid.mode = Some(aic_data::BuildingMode::Liquid);
    let forge = place(BuildingId::ForgeOfTheSky, [18, 6]);
    let mut thermal = place(BuildingId::ThermalBank, [26, 6]);
    thermal.initial_items.insert(ItemId::OriginiumOre, 30);
    thermal.initial_items.insert(ItemId::BatteryWulingHc, 10);

    let factory = BaseFactory {
        buildings: vec![refining_normal, refining_liquid, forge, thermal],
        ..BaseFactory::default()
    };
    let compiled = std::sync::Arc::new(
        aic_sim::region_compile(RegionId::Wuling, &[(wuling_city, &factory)])
            .expect("编译测试工厂应成功"),
    );

    // 1. 核对静态数据按模式声明的输入/输出槽位布局
    match &compiled.devices[0].behavior {
        aic_sim::compiler::DeviceBehavior::Machine {
            input_slots,
            output_slots,
            slot_cap,
            ..
        } => {
            assert_eq!(*slot_cap, 50);
            assert_eq!(
                *input_slots,
                aic_sim::world::SlotLimit::Separate(aic_data::SlotCounts::new(1, 0)),
                "精炼炉基础模式只有 1 个固态输入槽"
            );
            assert_eq!(
                *output_slots,
                aic_sim::world::SlotLimit::Separate(aic_data::SlotCounts::new(1, 0)),
                "精炼炉基础模式只有 1 个固态输出槽"
            );
        }
        other => panic!("预期 Machine，实际：{other:?}"),
    }
    match &compiled.devices[1].behavior {
        aic_sim::compiler::DeviceBehavior::Machine {
            input_slots,
            output_slots,
            ..
        } => {
            assert_eq!(
                *input_slots,
                aic_sim::world::SlotLimit::Separate(aic_data::SlotCounts::new(1, 1)),
                "精炼炉液体模式有 1 个固态输入槽 + 1 个流体输入槽"
            );
            assert_eq!(
                *output_slots,
                aic_sim::world::SlotLimit::Separate(aic_data::SlotCounts::new(1, 1)),
                "精炼炉液体模式有 1 个固态输出槽 + 1 个流体输出槽"
            );
        }
        other => panic!("预期 Machine，实际：{other:?}"),
    }

    // 2. 热能池仅有 1 个燃料槽，初始化装入第一种燃料后不会再装入第二种燃料
    let world = aic_sim::SimWorld::new(std::sync::Arc::clone(&compiled), SimOptions::default());
    assert_eq!(
        world.device_states()[3].inputs.slots.len(),
        1,
        "热能池仅有 1 个燃料槽，不能同时容纳两种燃料"
    );

    // 3. 天有洪炉（1 固态 + 1 液态输入槽）：固态与液态互不抢槽，单种上限均严格为 50
    let mut buf = aic_sim::world::ItemBuffer::default();
    let slots = aic_sim::world::SlotLimit::Separate(aic_data::SlotCounts::new(1, 1));
    assert!(buf.try_add(ItemId::Carbon, 50, 50, slots));
    assert!(
        !buf.try_add(ItemId::Carbon, 1, 50, slots),
        "同种物品上限应严格为 50"
    );
    assert!(
        !buf.try_add(ItemId::CarbonStabilized, 1, 50, slots),
        "仅 1 个固态槽时不得装入第二种固态原料"
    );
    assert!(
        buf.try_add(ItemId::WaterClean, 50, 50, slots),
        "液态槽应独立容纳 50 清水"
    );
    assert!(
        !buf.try_add(ItemId::WaterClean, 1, 50, slots),
        "液态单槽上限同样为 50"
    );
}

/// 投影区只能完全重合或完全分离；高架管道允许穿过投影区且不产生投影冲突。
#[test]
fn validate_formation_zones_require_exact_overlap_and_allow_overhead_pipes() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();

    let mut first = place(BuildingId::ForgeOfLuminanceBipolar, [10, 10]);
    let mut second = place(BuildingId::ForgeOfLuminanceBipolar, [10, 24]);
    second.rot = 180;
    first.rot = 0;
    let partial = factory_validate(
        base,
        &BaseFactory {
            buildings: vec![first.clone(), second],
            ..BaseFactory::default()
        },
    )
    .unwrap();
    assert!(
        partial
            .errors()
            .iter()
            .any(|message| message.contains("阵列区部分重叠")),
        "相交但不重合的阵列区应报错：{:?}",
        partial.errors()
    );

    let mut first = place(BuildingId::ForgeOfLuminanceBipolar, [9, 17]);
    first.rot = 0;
    let mut second = place(BuildingId::ForgeOfLuminanceBipolar, [18, 26]);
    second.rot = 180;
    let exact = factory_validate(
        base,
        &BaseFactory {
            buildings: vec![first, second],
            ..BaseFactory::default()
        },
    )
    .unwrap();
    assert!(
        exact
            .errors()
            .iter()
            .all(|message| !message.contains("阵列区")),
        "完全重合的阵列区应按叠阶处理，不应报阵列区错误：{:?}",
        exact.errors()
    );

    let pipe_through = factory_validate(
        base,
        &BaseFactory {
            buildings: vec![place(BuildingId::ForgeOfLuminanceBipolar, [10, 10])],
            pipes: vec![path(Direction::West, Direction::East, vec![[20, 12]])],
            ..BaseFactory::default()
        },
    )
    .unwrap();
    assert!(
        pipe_through
            .errors()
            .iter()
            .all(|message| !message.contains("阵列区")),
        "高架管道穿过阵列区不应产生阵列区错误：{:?}",
        pipe_through.errors()
    );

    let grounded_pipe_fitting = factory_validate(
        base,
        &BaseFactory {
            buildings: vec![
                place(BuildingId::ForgeOfLuminanceBipolar, [10, 10]),
                place(BuildingId::PipeSplitter, [20, 12]),
            ],
            ..BaseFactory::default()
        },
    )
    .unwrap();
    assert!(
        grounded_pipe_fitting
            .errors()
            .iter()
            .any(|message| message.contains("阵列区格")),
        "占据地面高度的管道分流器落入阵列区时应报错：{:?}",
        grounded_pipe_fitting.errors()
    );
}

/// 回归测试：单槽漏桶激活模型在 6/min 存在 19/21 拍到达抖动时零熄灭，且 18/min 限流速率精确。
#[test]
fn activation_leaky_bucket_absorbs_6_per_min_jitter_and_scales_to_18_per_min() {
    use aic_sim::world::activation_drain_per_tick;

    assert_eq!(activation_drain_per_tick(0), 0);
    assert_eq!(activation_drain_per_tick(1), 1);
    assert_eq!(activation_drain_per_tick(22), 1);
    assert_eq!(activation_drain_per_tick(23), 2);
    assert_eq!(activation_drain_per_tick(40), 2);
    assert_eq!(activation_drain_per_tick(41), 3);
    assert_eq!(activation_drain_per_tick(60), 3);
    assert_eq!(activation_drain_per_tick(61), 4);
    assert_eq!(activation_drain_per_tick(80), 4);
    assert_eq!(activation_drain_per_tick(81), 5);
    assert_eq!(activation_drain_per_tick(100), 5);

    // 场景 A：6/min 周期上人为施加 19/21 拍交替抖动（均值仍为 20 拍），验证零断活、零环境闪烁
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();
    let disperser = place(BuildingId::GasDispersingUnit, [4, 0]);
    let factory_jitter = BaseFactory {
        buildings: vec![disperser.clone()],
        ..BaseFactory::default()
    };
    let compiled =
        aic_sim::region_compile(RegionId::Wuling, &[(base, &factory_jitter)]).expect("编译应成功");
    let mut world = aic_sim::SimWorld::new(
        std::sync::Arc::new(compiled),
        SimOptions {
            power_mode: PowerMode::Infinite,
            stop_on_blackout: false,
            ..SimOptions::default()
        },
    );
    let disperser_idx = world
        .compiled()
        .devices
        .iter()
        .position(|d| d.kind == BuildingId::GasDispersingUnit)
        .expect("应存在气体散布机");
    let arrival_ticks: [u64; 6] = [0, 19, 40, 59, 80, 99];
    for tick in 0..115u64 {
        if arrival_ticks.contains(&tick) {
            let mut save = world.capture_save(BTreeMap::from([(
                "yinglongguan".to_string(),
                factory_jitter.clone(),
            )]));
            let runtime = save.runtime.as_mut().expect("应存在运行态快照");
            if let Some(dev_snap) = runtime
                .devices
                .iter_mut()
                .find(|d| d.kind == BuildingId::GasDispersingUnit)
            {
                if let Some(slot) = dev_snap
                    .activation
                    .iter_mut()
                    .find(|s| s.item == ItemId::Inergen)
                {
                    slot.count += 1;
                } else {
                    dev_snap.activation.push(aic_sim::save::SlotSnapshot {
                        item: ItemId::Inergen,
                        count: 1,
                    });
                }
            } else {
                runtime.devices.push(aic_sim::save::DeviceSnapshot {
                    zone: "yinglongguan".to_string(),
                    kind: BuildingId::GasDispersingUnit,
                    pos: [4, 0],
                    inputs: Vec::new(),
                    outputs: Vec::new(),
                    activation: vec![aic_sim::save::SlotSnapshot {
                        item: ItemId::Inergen,
                        count: 1,
                    }],
                    activation_energy: 0,
                    active_environment: None,
                    channels: Vec::new(),
                    last_recipe: None,
                    out_cursor: 0,
                    port_cooldowns: Vec::new(),
                });
            }
            let compiled_again =
                aic_sim::region_compile(RegionId::Wuling, &[(base, &factory_jitter)])
                    .expect("重编译应成功");
            world = aic_sim::SimWorld::new(
                std::sync::Arc::new(compiled_again),
                SimOptions {
                    power_mode: PowerMode::Infinite,
                    stop_on_blackout: false,
                    ..SimOptions::default()
                },
            );
            aic_sim::save::restore::restore_world_snapshot(
                &mut world,
                save.runtime.as_ref().expect("运行态快照应存在"),
            );
        }
        assert!(world.step());
        let st = &world.device_states()[disperser_idx];
        assert!(
            st.is_activated(),
            "第 {tick} 拍 19/21 拍抖动供气下激活态不应熄灭（energy={}）",
            st.activation_energy
        );
        assert_eq!(
            st.active_environment,
            Some(aic_data::EnvironmentKind::InertGas),
            "第 {tick} 拍 19/21 拍抖动供气下环境状态不应闪烁"
        );
    }

    // 场景 B：接入 18/min 管道准入口，稳态消耗应精确为 18/min
    let mut outlet = place(BuildingId::ConduitOutlet, [0, 0]);
    outlet.source = Some(ItemId::Acridgen);
    let mut limiter = place(BuildingId::PipeAdmission, [3, 1]);
    limiter.rot = 270;
    limiter.item = Some(ItemId::Acridgen);
    limiter.rate = Some(18);
    let factory_18 = BaseFactory {
        buildings: vec![outlet, limiter, disperser],
        ..BaseFactory::default()
    };
    let report_18 = region_simulate(
        RegionId::Wuling,
        &[(base, &factory_18)],
        SimOptions {
            duration_secs: 600,
            warmup_secs: 120,
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        },
    )
    .expect("18/min 限流激活口仿真应成功");
    let cons_18 = report_18
        .item_stat(ItemId::Acridgen)
        .map_or(0.0, |s| s.consumed_per_min);
    assert!(
        (cons_18 - 18.0).abs() < 0.2,
        "18/min 管道准入口下激活口应精确消耗 18/min，实测 {cons_18:.2}/min"
    );
}

/// 回归测试：满输出槽（50/50）且产销等速（30/min）时，Phase C 物流后补结算应消除 1 拍假阻塞与掉速。
#[test]
fn full_output_buffer_exact_ratio_machine_has_zero_false_blockage() {
    use aic_sim::save::{
        DeviceSnapshot, RegionSave, SAVE_FORMAT_VERSION, SlotSnapshot, WorldSnapshot,
    };

    let mut u = place(BuildingId::WarehouseUnloader, [5, 0]);
    u.item = Some(ItemId::OriginiumOre); // (6, 0) S
    let r = place(BuildingId::RefiningUnit, [5, 2]); // (6, 2) N 入, (6, 4) S 出
    let l = place(BuildingId::WarehouseLoader, [5, 6]); // (6, 6) N 入
    let factory = BaseFactory {
        buildings: vec![u, r, l],
        belts: vec![
            path(Direction::North, Direction::South, vec![[6, 1]]),
            path(Direction::North, Direction::South, vec![[6, 5]]),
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
            nodes: Vec::new(),
            devices: vec![DeviceSnapshot {
                zone: "yinglongguan".to_string(),
                kind: BuildingId::RefiningUnit,
                pos: [5, 2],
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
                last_recipe: None,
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

/// 回归测试：路径尾格进入下游设备时产出明确 `departed_items` 与 `node_passed_total`，阵列原地转化不产生离队事件。
#[test]
fn departed_items_tracks_path_end_delivery_and_ignores_in_place_conversion() {
    let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
    let mut unloader = place(BuildingId::WarehouseUnloader, [1, 1]);
    unloader.item = Some(ItemId::OriginiumOre); // (2, 1) S
    let loader = place(BuildingId::WarehouseLoader, [1, 4]); // (2, 4) N 入
    let factory = BaseFactory {
        buildings: vec![unloader, loader],
        belts: vec![path(
            Direction::North,
            Direction::South,
            vec![[2, 2], [2, 3]],
        )],
        initial_warehouse: BTreeMap::from([(ItemId::OriginiumOre, 10)]),
        ..BaseFactory::default()
    };
    let compiled =
        aic_sim::region_compile(RegionId::Wuling, &[(base, &factory)]).expect("编译应成功");
    let seg_nid = compiled
        .nodes
        .iter()
        .position(|n| n.kind == aic_sim::compiler::LogisticsNodeKind::BeltSegment)
        .expect("应存在传送带段节点");
    let mut world = aic_sim::SimWorld::new(
        std::sync::Arc::new(compiled),
        SimOptions {
            power_mode: PowerMode::Infinite,
            stop_on_blackout: false,
            ..SimOptions::default()
        },
    );

    let mut observed_departures = 0usize;
    for _ in 0..20 {
        assert!(world.step());
        for dep in world.departed_items() {
            assert_eq!(dep.channel, aic_sim::compiler::ChannelKind::Belt);
            assert_eq!([dep.x, dep.y], [2, 3]);
            assert_eq!(dep.item_id, ItemId::OriginiumOre);
            observed_departures += 1;
        }
    }
    assert!(
        observed_departures >= 2,
        "尾格进入存货口时应产出明确离队事件"
    );
    assert_eq!(
        world.node_passed_total(seg_nid),
        observed_departures as u64,
        "路径段累计放行计数应与离队事件数一致"
    );
}

/// 连续路径原型只能通过 belts / pipes 声明，不能作为普通建筑混入 buildings 后被静默丢弃。
#[test]
fn path_prototypes_are_rejected_as_building_placements() {
    for kind in [BuildingId::Belt, BuildingId::Pipe] {
        let factory = BaseFactory {
            buildings: vec![place(kind, [6, 6])],
            ..BaseFactory::default()
        };
        let report = factory_validate(
            CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap(),
            &factory,
        )
        .expect("校验路径原型误放应正常返回报告");
        assert!(
            report
                .errors()
                .iter()
                .any(|message| message.contains("连续路径原型")),
            "{kind:?} 应产生明确的路径原型误放错误：{:?}",
            report.issues
        );
        assert!(
            aic_sim::region_compile(
                RegionId::Wuling,
                &[(
                    CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap(),
                    &factory
                )]
            )
            .is_err(),
            "{kind:?} 误放进 buildings 时不得静默编译成空拓扑"
        );
    }
}

/// 同一物理连续传送带拆成相邻两段存储时，编译结果与单段完全等价，逐拍运行态也一致。
#[test]
fn adjacent_path_segments_are_canonicalized_as_one_topological_node() {
    use std::sync::Arc;

    use aic_sim::compiler::LogisticsNodeKind;
    use aic_sim::{PowerMode, SimWorld, region_compile};

    let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
    let mut unloader = place(BuildingId::WarehouseUnloader, [1, 1]);
    unloader.item = Some(ItemId::OriginiumOre);
    let loader = place(BuildingId::WarehouseLoader, [1, 4]);
    let buildings = vec![unloader, loader];
    let merged_factory = BaseFactory {
        buildings: buildings.clone(),
        belts: vec![path(
            Direction::North,
            Direction::South,
            vec![[2, 2], [2, 3]],
        )],
        initial_warehouse: BTreeMap::from([(ItemId::OriginiumOre, 20)]),
        ..BaseFactory::default()
    };
    let split_factory = BaseFactory {
        buildings,
        belts: vec![
            path(Direction::North, Direction::South, vec![[2, 2]]),
            path(Direction::North, Direction::South, vec![[2, 3]]),
        ],
        initial_warehouse: BTreeMap::from([(ItemId::OriginiumOre, 20)]),
        ..BaseFactory::default()
    };
    for factory in [&merged_factory, &split_factory] {
        let report = factory_validate(base, factory).expect("校验应成功返回");
        assert!(
            report.is_valid(),
            "相邻路径段应被静态校验接受：{:?}",
            report.errors()
        );
    }

    let merged_compiled =
        region_compile(RegionId::Wuling, &[(base, &merged_factory)]).expect("单段路径应可编译");
    let split_compiled =
        region_compile(RegionId::Wuling, &[(base, &split_factory)]).expect("相邻两段应可编译");
    let split_nodes: Vec<_> = split_compiled
        .nodes
        .iter()
        .filter(|node| node.kind == LogisticsNodeKind::BeltSegment)
        .collect();
    assert_eq!(split_nodes.len(), 1, "相邻两段应合并为一个拓扑节点");
    assert_eq!(split_nodes[0].cell_len, 2, "合并后的节点应保留两个连续格槽");
    assert_eq!(split_nodes[0].start_pos, [2, 2]);
    assert_eq!(split_nodes[0].end_pos, [2, 3]);
    assert_eq!(
        split_compiled.transfer_schedule.len(),
        merged_compiled.transfer_schedule.len(),
        "分段方式不应增加调度动作数量"
    );

    let options = || SimOptions {
        power_mode: PowerMode::Infinite,
        stop_on_blackout: false,
        ..SimOptions::default()
    };
    let mut merged_world = SimWorld::new(Arc::new(merged_compiled), options());
    let mut split_world = SimWorld::new(Arc::new(split_compiled), options());
    for tick in 0..40 {
        assert_eq!(
            merged_world.step(),
            split_world.step(),
            "第 {tick} 拍世界是否终止应一致"
        );
        assert_eq!(
            merged_world.capture_save(BTreeMap::new()).runtime,
            split_world.capture_save(BTreeMap::new()).runtime,
            "第 {tick} 拍完整运行态应逐字段一致"
        );
    }
}
