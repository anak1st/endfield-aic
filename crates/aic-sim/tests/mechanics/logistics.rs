//! 物流运行场景：桥接隔离、阻尼路由、存取线联动、储存箱上传、准入口激活与路径离队。

use super::*;

/// 校验十字桥接器能够自动推导南北/东西双向流向，并保持两条交叉物流互不串料。
#[test]
fn connector_dual_channel_crossing_keeps_streams_isolated() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();

    // 纵向流（北→南）：辉铜能量块从 (10, 6) 取货口经 (10, 7)→(10, 8 桥接)→(10, 9) 送入 (9, 10) 重建供应端口；
    // 横向流（西→东）：赤铜矿从 (6, 8) 旋转取货口（东出）经 (9, 8)→(10, 8 桥接)→(11, 8) 送入 (12, 7) 存货口（西入）。
    let mut unloader_ns = place(BuildingId::WarehouseUnloader, [9, 6]);
    unloader_ns.item = Some(ItemId::CupriumBrightCube); // 3×1，输出在 (10, 6) South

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
            place(BuildingId::WarehouseBusSource, [9, 2]),
            place(BuildingId::WarehouseBusSource, [4, 4]),
            place(BuildingId::WarehouseBusSource, [13, 7]),
        ],
        belts: vec![
            path(Direction::North, Direction::South, vec![[10, 7]]),
            path(Direction::North, Direction::South, vec![[10, 9]]),
            path(Direction::West, Direction::East, vec![[9, 8]]),
            path(Direction::West, Direction::East, vec![[11, 8]]),
        ],
        initial_warehouse: BTreeMap::from([
            (ItemId::CupriumBrightCube, 500),
            (ItemId::CupriumOre, 500),
        ]),
        ..BaseFactory::default()
    };

    let (report, next_save) = aic_sim::RegionSave::from_bases(RegionId::Wuling, &[(base, &layout)])
        .simulate(SimOptions {
            duration_secs: 180,
            warmup_secs: 60,
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        })
        .expect("桥接交叉仿真应成功");

    let cube = report.item_stat(ItemId::CupriumBrightCube).unwrap();
    let cup = report.item_stat(ItemId::CupriumOre).unwrap();
    let stored_cubes = next_save
        .runtime
        .as_ref()
        .and_then(|rt| {
            rt.rebuilding_supply
                .get(&ItemId::CupriumBrightCube)
                .copied()
        })
        .unwrap_or(0);
    assert!(
        (cube.warehouse_out_per_min - 30.0).abs() < 0.5
            && cube.warehouse_in_per_min < 0.1
            && stored_cubes >= 85,
        "纵向辉铜能量块应全部进入重建供应端口（缓存积压 {stored_cubes}），不应串入横向存货口：{cube:?}"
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
    // - 入口 (11,5) 接取货口 (10,3) 经 (11,4) 以 30/min 匀速供给辉铜能量块；
    // - 南左口 (10,7) 直连汇流器 (10,8) -> 重建供应端口 (9,9)（阻尼 = 1，直接到目标）；
    // - 南右口 (12,7) 接传送带 (12,8) -> 分流器 (12,9) -> 传送带 (12,10) -> 存货口 (11,11)（阻尼 = 3）。
    // 因汇流路径阻尼 1 < 非汇流路径阻尼 3，30/min 辉铜能量块应 100% 优先走左路（重建供应端口），右路为 0。
    let mut unloader = place(BuildingId::WarehouseUnloader, [10, 7]);
    unloader.item = Some(ItemId::CupriumBrightCube); // 输出 (11, 7) S

    let mut stash = place(BuildingId::ProtocolStash, [10, 9]);
    stash.storage_mode = true; // 关闭无线上传，仅作多出口中继

    let layout = BaseFactory {
        buildings: vec![
            unloader,
            stash,
            place(BuildingId::BeltConverger, [10, 12]),
            place(BuildingId::RebuildingSupplyPort, [8, 13]), // 北口含 (10,13) N，占 x=8..=10
            place(BuildingId::BeltSplitter, [12, 13]),
            place(BuildingId::WarehouseLoader, [11, 15]), // 北口 (12,15) N
            place(BuildingId::WarehouseBusSource, [10, 3]), // 取货口背部北侧
            place(BuildingId::WarehouseBusSource, [11, 16]), // 存货口背部南侧
        ],
        belts: vec![
            path(Direction::North, Direction::South, vec![[11, 8]]),
            path(Direction::North, Direction::South, vec![[12, 12]]),
            path(Direction::North, Direction::South, vec![[12, 14]]),
        ],
        initial_warehouse: BTreeMap::from([(ItemId::CupriumBrightCube, 500)]),
        ..BaseFactory::default()
    };

    let (report, next_save) = aic_sim::RegionSave::from_bases(RegionId::Wuling, &[(base, &layout)])
        .simulate(SimOptions {
            duration_secs: 180,
            warmup_secs: 60,
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        })
        .expect("阻尼优先级仿真应成功");

    let cube = report.item_stat(ItemId::CupriumBrightCube).unwrap();
    let stored_cubes = next_save
        .runtime
        .as_ref()
        .and_then(|rt| {
            rt.rebuilding_supply
                .get(&ItemId::CupriumBrightCube)
                .copied()
        })
        .unwrap_or(0);
    assert!(
        (cube.warehouse_out_per_min - 30.0).abs() < 0.5
            && cube.warehouse_in_per_min < 0.1
            && stored_cubes >= 85,
        "低阻尼汇流路径应独占 30/min 物料进入重建端口（积压 {stored_cubes}）而不泄漏至高阻尼路径：{cube:?}"
    );
}

/// 校验协议储存箱的两项核心实机机制：
/// 1. 无线开启且下游畅通时，物品直接通过不触发上传；下游堵塞产生积压时按 10s 周期上传总仓；
/// 2. 手动关闭开关（`disabled: true`）后仍允许传送带正常进出直通，但不耗电也不上传。
#[test]
fn protocol_stash_uploads_only_backlog_and_passes_through_when_disabled() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();

    // 场景 A：开启无线上传，但下游畅通直连重建供应端口 -> 任务物品直通离开，上传入仓应为 0。
    let mut unloader_a = place(BuildingId::WarehouseUnloader, [10, 4]);
    unloader_a.item = Some(ItemId::CupriumBrightCube);
    let layout_passthrough = BaseFactory {
        buildings: vec![
            unloader_a,
            place(BuildingId::ProtocolStash, [10, 6]),
            place(BuildingId::RebuildingSupplyPort, [10, 10]),
            place(BuildingId::WarehouseBusSource, [10, 0]),
        ],
        belts: vec![
            path(Direction::North, Direction::South, vec![[11, 5]]),
            path(Direction::North, Direction::South, vec![[11, 9]]),
        ],
        initial_warehouse: BTreeMap::from([(ItemId::CupriumBrightCube, 500)]),
        ..BaseFactory::default()
    };
    let (report_a, next_save_a) =
        aic_sim::RegionSave::from_bases(RegionId::Wuling, &[(base, &layout_passthrough)])
            .simulate(SimOptions {
                duration_secs: 180,
                warmup_secs: 60,
                power_mode: PowerMode::Strict, // 5W < 200W 协议核心，严格模式满电
                ..SimOptions::default()
            })
            .unwrap();
    let cube_a = report_a.item_stat(ItemId::CupriumBrightCube).unwrap();
    let stored_cubes_a = next_save_a
        .runtime
        .as_ref()
        .and_then(|rt| {
            rt.rebuilding_supply
                .get(&ItemId::CupriumBrightCube)
                .copied()
        })
        .unwrap_or(0);
    assert!(
        (cube_a.warehouse_out_per_min - 30.0).abs() < 0.5
            && cube_a.warehouse_in_per_min < 0.1
            && stored_cubes_a >= 85,
        "下游畅通时协议储存箱应直通放行至重建端口（积压 {stored_cubes_a}）而不误上传：{cube_a:?}"
    );

    // 场景 B：开启无线上传且无下游输出（全部积压在箱内）-> 每 10s 上传总仓，速率达 30/min。
    let mut unloader_b = place(BuildingId::WarehouseUnloader, [10, 4]);
    unloader_b.item = Some(ItemId::OriginiumOre);
    let layout_backlog = BaseFactory {
        buildings: vec![
            unloader_b,
            place(BuildingId::ProtocolStash, [10, 6]),
            place(BuildingId::WarehouseBusSource, [10, 0]),
        ],
        belts: vec![path(Direction::North, Direction::South, vec![[11, 5]])],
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
    let mut unloader_c = place(BuildingId::WarehouseUnloader, [10, 4]);
    unloader_c.item = Some(ItemId::CupriumBrightCube);
    let mut disabled_stash = place(BuildingId::ProtocolStash, [10, 6]);
    disabled_stash.disabled = true;
    let layout_disabled = BaseFactory {
        buildings: vec![
            unloader_c,
            disabled_stash,
            place(BuildingId::RebuildingSupplyPort, [10, 10]),
            place(BuildingId::WarehouseBusSource, [10, 0]),
        ],
        belts: vec![
            path(Direction::North, Direction::South, vec![[11, 5]]),
            path(Direction::North, Direction::South, vec![[11, 9]]),
        ],
        initial_warehouse: BTreeMap::from([(ItemId::CupriumBrightCube, 500)]),
        ..BaseFactory::default()
    };
    let (report_c, next_save_c) =
        aic_sim::RegionSave::from_bases(RegionId::Wuling, &[(base, &layout_disabled)])
            .simulate(SimOptions {
                duration_secs: 180,
                warmup_secs: 60,
                power_mode: PowerMode::Strict,
                ..SimOptions::default()
            })
            .unwrap();
    assert_eq!(report_c.power_demand, 0, "关闭状态的协议储存箱应 0W 耗电");
    let cube_c = report_c.item_stat(ItemId::CupriumBrightCube).unwrap();
    let stored_cubes_c = next_save_c
        .runtime
        .as_ref()
        .and_then(|rt| {
            rt.rebuilding_supply
                .get(&ItemId::CupriumBrightCube)
                .copied()
        })
        .unwrap_or(0);
    assert!(
        (cube_c.warehouse_out_per_min - 30.0).abs() < 0.5
            && cube_c.warehouse_in_per_min < 0.1
            && stored_cubes_c >= 85,
        "关闭状态的协议储存箱仍应允许传送带正常进出直通至重建端口（积压 {stored_cubes_c}）：{cube_c:?}"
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
            rebuilding_supply: BTreeMap::new(),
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
                    recent_recipes: Vec::new(),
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
                    recent_recipes: Vec::new(),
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
                    recent_recipes: Vec::new(),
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

/// 回归测试：路径尾格进入下游设备时产出明确 `departed_items` 与 `node_passed_total`，阵列原地转化不产生离队事件。
#[test]
fn departed_items_tracks_path_end_delivery_and_ignores_in_place_conversion() {
    let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
    let mut unloader = place(BuildingId::WarehouseUnloader, [1, 5]);
    unloader.item = Some(ItemId::OriginiumOre); // (2, 5) S
    let loader = place(BuildingId::WarehouseLoader, [1, 8]); // (2, 8) N 入
    let factory = BaseFactory {
        buildings: vec![
            unloader,
            loader,
            place(BuildingId::WarehouseBusSource, [1, 1]),
            place(BuildingId::WarehouseBusSource, [1, 9]),
        ],
        belts: vec![path(
            Direction::North,
            Direction::South,
            vec![[2, 6], [2, 7]],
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
            assert_eq!([dep.x, dep.y], [2, 7]);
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

/// 管道准入口替换管道中的一格：未限速时保持 120/min 满速；只选过滤物品仅过滤、不降速。
#[test]
fn pipe_admission_replaces_pipe_cell_at_full_rate_without_speed_limit() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();
    let run = |filter: Option<ItemId>| {
        let mut outlet = place(BuildingId::ConduitOutlet, [0, 0]);
        outlet.source = Some(ItemId::WaterClean);
        let mut admission = place(BuildingId::PipeAdmission, [4, 1]);
        admission.rot = 270;
        admission.item = filter;
        let mut sink = place(BuildingId::ConduitInlet, [6, 0]);
        sink.sink = true;
        let factory = BaseFactory {
            buildings: vec![outlet, admission, sink],
            pipes: vec![
                PathSegment {
                    dir_in: Direction::West,
                    dir_out: Direction::East,
                    pts: vec![[3, 1]],
                },
                PathSegment {
                    dir_in: Direction::West,
                    dir_out: Direction::East,
                    pts: vec![[5, 1]],
                },
            ],
            ..BaseFactory::default()
        };
        let report = region_simulate(
            RegionId::Wuling,
            &[(base, &factory)],
            SimOptions {
                duration_secs: 300,
                warmup_secs: 60,
                power_mode: PowerMode::Infinite,
                ..SimOptions::default()
            },
        )
        .expect("准入口替换管格的全速仿真应成功");
        report
            .item_stat(ItemId::WaterClean)
            .map_or(0.0, |s| s.external_sunk_per_min)
    };

    for (label, filter) in [
        ("未配置准入口", None),
        ("仅选择过滤物品", Some(ItemId::WaterClean)),
    ] {
        let rate = run(filter);
        assert!(
            (rate - 120.0).abs() < 0.2,
            "{label} 未开启限速时应保持管道 120/min 满速，实测 {rate:.2}"
        );
    }
    assert_eq!(run(Some(ItemId::AcidPrecipitation)), 0.0);
}

/// 校验多个暗管出口超额争抢同一地区有限气体配额时按可复现随机公平分配，不饿死靠后入口。
#[test]
fn limited_external_gas_contends_fairly_across_multiple_outlets() {
    let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
    // 4 台多口暗管出口（每台 2 口 = 240/min，总需求 960/min）同时争抢武陵 340/min 息壤气，
    // 每台直连外排暗管入口持续抽空缓存，保证全周期处于供不应求竞争状态。
    let mut buildings = Vec::new();
    let mut pipes = Vec::new();
    for idx in 0..4u16 {
        let y = 2 + idx * 7;
        let mut outlet = place(BuildingId::ConduitOutletManifold, [2, y]);
        outlet.source = Some(ItemId::Xiragen);
        let mut sink = place(BuildingId::ConduitInletManifold, [7, y]);
        sink.sink = true;
        buildings.push(outlet);
        buildings.push(sink);
        for dy in [1, 3] {
            pipes.push(PathSegment {
                dir_in: Direction::West,
                dir_out: Direction::East,
                pts: vec![[5, y + dy], [6, y + dy]],
            });
        }
    }
    let compiled = aic_sim::region_compile(
        RegionId::Wuling,
        &[(
            base,
            &BaseFactory {
                buildings,
                pipes,
                ..BaseFactory::default()
            },
        )],
    )
    .expect("有限气体竞争测试拓扑应合法");
    let mut world = aic_sim::SimWorld::new(
        std::sync::Arc::new(compiled),
        SimOptions {
            power_mode: PowerMode::Infinite,
            stop_on_blackout: false,
            ..SimOptions::default()
        },
    );
    // 分别记录 4 台外排暗管入口收到（即对应出口拿到）的总件数。
    let mut received = [0u64; 4];
    for _ in 0..400 {
        assert!(world.step());
        for (idx, score) in received.iter_mut().enumerate() {
            let outlet_buf = world.device_states()[idx * 2].inputs.count(ItemId::Xiragen);
            let pipe_top = usize::from(world.cells()[idx * 4].item.is_some());
            let pipe_bot = usize::from(world.cells()[idx * 4 + 2].item.is_some());
            *score += u64::from(outlet_buf) + (pipe_top + pipe_bot) as u64;
        }
    }
    for (idx, &score) in received.iter().enumerate() {
        assert!(
            score > 0,
            "公平竞争下第 {idx} 台暗管出口不应被饿死，观测累计={received:?}"
        );
    }
}
