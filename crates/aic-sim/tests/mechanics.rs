//! 仿真引擎核心机制的独立场景测试。
//!
//! 本测试集通过最小化合成布局直接检验引擎自身的核心机制与边界条件：
//! - 静态校验（开关合法性、仓储模式、双层占地与高架管道跨越权限、供电覆盖）；
//! - 十字桥接双通道流向自动推导与互不串料；
//! - 逆拓扑推拉分层下的阻尼优先级（短阻尼优先并在阻塞时自动溢流）；
//! - 协议储存箱 10 秒周期仅上传积压件，以及关闭电源/仓储模式仍允许传送带直通；
//! - 反应池任意固态入料与“输出阻塞通道数 ≥ 2 时自动清槽（1 通道不清槽）”；
//! - 严格电网模式断电即时中止、冷启动热能池自恢复与无限电力模式对比。

use std::collections::BTreeMap;

use aic_data::{BuildingId, CATALOG, Direction, ItemId, RegionId};
use aic_sim::{
    BaseLayout, BuildingPlacement, PathSegment, PowerMode, SimOptions, layout_validate,
    region_simulate,
};

/// 构造默认字段的建筑摆放辅助函数，便于声明式拼装最小测试场景。
fn place(kind: BuildingId, pos: [u16; 2]) -> BuildingPlacement {
    BuildingPlacement {
        kind,
        pos,
        rot: 0,
        mode: None,
        item: None,
        rate: None,
        limit: None,
        disabled: false,
        storage_mode: false,
        initial_items: BTreeMap::new(),
        projections: Vec::new(),
        auto_clear: false,
        outputs: None,
        source: None,
        sink: false,
    }
}

/// 构造正交折线路径段辅助函数。
fn path(dir_in: Direction, dir_out: Direction, pts: Vec<[u16; 2]>) -> PathSegment {
    PathSegment {
        dir_in,
        dir_out,
        pts,
    }
}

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
        let report = layout_validate(base, &BaseLayout {
            buildings: vec![b],
            ..BaseLayout::default()
        })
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
        let report = layout_validate(base, &BaseLayout {
            buildings: vec![b],
            ..BaseLayout::default()
        })
        .unwrap();
        assert!(
            report.is_valid(),
            "支持开关的 {:?} 设置 disabled=true 应通过校验：{:?}",
            kind,
            report.errors
        );
        assert_eq!(report.power_demand, 0, "关闭状态的设备不应计入额定耗电");
    }

    // 2. 非协议储存箱设置 storage_mode=true 必须报错。
    let mut bad_storage = place(BuildingId::RefiningUnit, [10, 10]);
    bad_storage.storage_mode = true;
    let report = layout_validate(base, &BaseLayout {
        buildings: vec![bad_storage],
        ..BaseLayout::default()
    })
    .unwrap();
    assert!(!report.is_valid(), "非协议储存箱启用仓储模式应报错");

    // 3. 高架管道可跨越地面传送带，但不能跨越普通不可跨越地面建筑（如精炼炉）。
    let ok_overhead = layout_validate(base, &BaseLayout {
        belts: vec![path(Direction::North, Direction::South, vec![[10, 10]])],
        pipes: vec![path(Direction::West, Direction::East, vec![[10, 10]])],
        ..BaseLayout::default()
    })
    .unwrap();
    assert!(
        ok_overhead.is_valid(),
        "高架管道跨越地面传送带应合法：{:?}",
        ok_overhead.errors
    );

    let bad_overhead = layout_validate(base, &BaseLayout {
        buildings: vec![place(BuildingId::RefiningUnit, [10, 10])],
        pipes: vec![path(Direction::West, Direction::East, vec![[11, 11]])],
        ..BaseLayout::default()
    })
    .unwrap();
    assert!(!bad_overhead.is_valid(), "高架管道跨越普通生产建筑应报错");

    // 4. 存在供电桩时，超出供电范围的耗电生产机应报错，而协议储存箱在供电范围外合法（仅停用无线上传）。
    let report_unpowered = layout_validate(base, &BaseLayout {
        buildings: vec![
            place(BuildingId::RelayTower, [0, 0]),
            place(BuildingId::RefiningUnit, [30, 30]),
        ],
        ..BaseLayout::default()
    })
    .unwrap();
    assert!(!report_unpowered.is_valid(), "供电范围外的耗电生产机应报错");

    let report_stash_unpowered = layout_validate(base, &BaseLayout {
        buildings: vec![
            place(BuildingId::RelayTower, [0, 0]),
            place(BuildingId::ProtocolStash, [30, 30]),
        ],
        ..BaseLayout::default()
    })
    .unwrap();
    assert!(
        report_stash_unpowered.is_valid(),
        "协议储存箱位于供电范围外应合法：{:?}",
        report_stash_unpowered.errors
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

    let layout = BaseLayout {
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
        initial_warehouse: BTreeMap::from([
            (ItemId::OriginiumOre, 500),
            (ItemId::CupriumOre, 500),
        ]),
        ..BaseLayout::default()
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

    let layout = BaseLayout {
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
        ..BaseLayout::default()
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
    let layout_passthrough = BaseLayout {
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
        ..BaseLayout::default()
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
    let layout_backlog = BaseLayout {
        buildings: vec![unloader_b, place(BuildingId::ProtocolStash, [10, 4])],
        belts: vec![path(Direction::North, Direction::South, vec![[11, 3]])],
        initial_warehouse: BTreeMap::from([(ItemId::OriginiumOre, 500)]),
        ..BaseLayout::default()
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
    let layout_disabled = BaseLayout {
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
        ..BaseLayout::default()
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
    let run_reactor_case = |with_second_powder: bool| {
        let mut water_src = place(BuildingId::ConduitOutlet, [6, 10]);
        water_src.source = Some(ItemId::WaterClean);

        let mut u_solid = place(BuildingId::WarehouseUnloader, [8, 6]);
        u_solid.item = Some(ItemId::CupriumOre); // 输出 (9, 6) S -> 经 (9,7)->(11,7)->(11,9) 进 (11,10) N

        let mut u_yazhen = place(BuildingId::WarehouseUnloader, [11, 5]);
        u_yazhen.item = Some(ItemId::YazhenPowder); // 输出 (12, 5) S -> 经 (12,6)->(12,9) 进 (12,10) N

        let mut buildings = vec![
            place(BuildingId::ReactorCrucibleExpanded, [10, 10]),
            water_src,
            u_solid,
            u_yazhen,
        ];
        let mut belts = vec![
            path(
                Direction::North,
                Direction::South,
                vec![[9, 7], [11, 7], [11, 9]],
            ),
            path(Direction::North, Direction::South, vec![[12, 6], [12, 9]]),
        ];
        let mut init_wh = BTreeMap::from([
            (ItemId::CupriumOre, 2000),
            (ItemId::YazhenPowder, 2000),
        ]);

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

        let layout = BaseLayout {
            buildings,
            belts,
            pipes: vec![path(Direction::West, Direction::East, vec![[9, 11]])],
            initial_warehouse: init_wh,
            ..BaseLayout::default()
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

    // 仅 1 条通道阻塞：缓冲槽装满 50 个赤铜矿后即停滞，不触发清槽（消耗 = 0）
    let single_blocked = run_reactor_case(false);
    let cleared_single = single_blocked
        .machine_stats
        .iter()
        .find(|m| m.building == BuildingId::ReactorCrucibleExpanded)
        .map_or(0, |m| m.overflow_cleared);
    assert_eq!(cleared_single, 0, "仅 1 条通道阻塞时不应触发自动清槽");

    // 2 条通道同时阻塞：触发周期性自动清槽，持续清空传入的非配方固态赤铜矿
    let dual_blocked = run_reactor_case(true);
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
    let overloaded = BaseLayout {
        buildings: vec![
            place(BuildingId::ReactorCrucibleExpanded, [0, 0]),
            place(BuildingId::ReactorCrucibleExpanded, [7, 0]),
            place(BuildingId::ReactorCrucibleExpanded, [14, 0]),
        ],
        ..BaseLayout::default()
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
    let recoverable = BaseLayout {
        buildings: vec![
            place(BuildingId::ReactorCrucibleExpanded, [0, 0]),
            place(BuildingId::ReactorCrucibleExpanded, [7, 0]),
            place(BuildingId::ReactorCrucibleExpanded, [14, 0]),
            fuel_unloader,
            place(BuildingId::ThermalBank, [23, 2]), // 北口 (23, 2) N
        ],
        belts: vec![path(Direction::North, Direction::South, vec![[23, 1]])],
        initial_warehouse: BTreeMap::from([(ItemId::BatteryWulingSc, 50)]),
        ..BaseLayout::default()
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
    assert_eq!(strict_ok.blackout_secs, 0, "预热后的稳态窗口应保持 0 秒断电");
    assert!(
        (strict_ok.avg_power_generation - 3400.0).abs() < 50.0,
        "稳态发电应为 200W 核心 + 3200W 中容武陵电池 = 3400W，实测 {:.0}W",
        strict_ok.avg_power_generation
    );
}
