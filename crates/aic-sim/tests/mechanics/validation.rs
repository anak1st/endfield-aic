//! 静态校验场景：开关与字段权限、端口槽位、存取线依赖、物态约束、槽位容量与阵列区几何。

use super::*;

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
        let report = validate_factory(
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
        let report = validate_factory(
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
    let report = validate_factory(
        base,
        &BaseFactory {
            buildings: vec![bad_storage],
            ..BaseFactory::default()
        },
    )
    .unwrap();
    assert!(!report.is_valid(), "非协议储存箱启用仓储模式应报错");

    // 3. 高架管道可跨越地面传送带，但不能跨越普通不可跨越地面建筑（如精炼炉）。
    let ok_overhead = validate_factory(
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

    let bad_overhead = validate_factory(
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
    let admission_over_belt = validate_factory(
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

    let fitting_over_belt = validate_factory(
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

    // 4. 存在供电桩时，超出供电范围的耗电生产机应报供电告警（允许局内先建后补电），而协议储存箱在供电范围外无告警。
    let report_unpowered = validate_factory(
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
    assert!(
        report_unpowered.is_valid(),
        "未覆盖供电的耗电设备不应阻断建造与编译：{:?}",
        report_unpowered.errors()
    );
    assert!(
        report_unpowered
            .issues
            .iter()
            .any(|i| i.code == aic_sim::IssueCode::Power
                && i.severity == aic_sim::IssueSeverity::Warning),
        "供电范围外的耗电生产机应报供电告警"
    );
    assert_eq!(report_unpowered.power_demand, 0);

    let report_stash_unpowered = validate_factory(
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
    assert!(
        !report_stash_unpowered
            .issues
            .iter()
            .any(|i| i.code == aic_sim::IssueCode::Power),
        "协议储存箱位于供电范围外不应报供电告警"
    );
    assert_eq!(report_stash_unpowered.power_demand, 0);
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

    let v1 = validate_factory(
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
    let v2 = validate_factory(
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
    let v3 = validate_factory(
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
        "背部未贴合已连通的存取线源桩或基段",
        "未贴合存取线的取货口应报错",
    );
    assert_no_issue_code(&v3, IssueCode::Limit, "存取线组件数量不应纳入仿真上限校验");
}

/// 校验武陵自建存取线依赖：基段须递归连通源桩，出入口仅允许背部贴合已连通的源桩或基段。
#[test]
fn buildable_bus_requires_source_rooted_chain_and_back_contact() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();

    // 没有任何存取线组件时，出入口也必须报错，不能整体跳过。
    let orphan = BaseFactory {
        buildings: vec![
            place(BuildingId::WarehouseUnloader, [10, 10]),
            place(BuildingId::WarehouseLoader, [16, 10]),
        ],
        ..BaseFactory::default()
    };
    let orphan_report = validate_factory(base, &orphan).expect("校验应正常返回报告");
    assert_issue(
        &orphan_report,
        IssueSeverity::Error,
        IssueCode::Path,
        [10, 10],
        "仓库取货口(10,10) 背部未贴合已连通的存取线源桩或基段",
        "零存取线组件时取货口不得被跳过",
    );
    assert_issue(
        &orphan_report,
        IssueSeverity::Error,
        IssueCode::Path,
        [16, 10],
        "仓库存货口(16,10) 背部未贴合已连通的存取线源桩或基段",
        "零存取线组件时存货口不得被跳过",
    );

    // 源桩 → 基段1 → 基段2 逐块贴合；取货口背部贴基段2，存货口背部直贴另一源桩。
    let mut chain_seg_1 = place(BuildingId::WarehouseBusSegment, [4, 0]);
    chain_seg_1.rot = 90; // 旋成 8×4
    let mut chain_seg_2 = place(BuildingId::WarehouseBusSegment, [12, 0]);
    chain_seg_2.rot = 90;
    let valid = BaseFactory {
        buildings: vec![
            place(BuildingId::WarehouseBusSource, [0, 0]),
            chain_seg_1,
            chain_seg_2,
            place(BuildingId::WarehouseUnloader, [13, 4]),
            place(BuildingId::WarehouseBusSource, [20, 5]),
            place(BuildingId::WarehouseLoader, [20, 4]),
        ],
        ..BaseFactory::default()
    };
    let valid_report = validate_factory(base, &valid).expect("校验应正常返回报告");
    assert!(
        valid_report.is_valid(),
        "逐块连回源桩的基段与背部贴合的出入口应合法：{:?}",
        valid_report.errors()
    );
    assert_no_issue_code(
        &valid_report,
        IssueCode::Path,
        "合法的存取线链与背部贴合不应产生 Path 问题",
    );

    // 源桩与基段仅斜角相邻不算贴合；取货口背部贴着该未连通基段仍应报错。
    let diagonal = BaseFactory {
        buildings: vec![
            place(BuildingId::WarehouseBusSource, [0, 0]),
            place(BuildingId::WarehouseBusSegment, [4, 4]), // 仅斜角接触源桩
            place(BuildingId::WarehouseUnloader, [4, 12]),
        ],
        ..BaseFactory::default()
    };
    let diagonal_report = validate_factory(base, &diagonal).expect("校验应正常返回报告");
    assert_issue(
        &diagonal_report,
        IssueSeverity::Error,
        IssueCode::Path,
        [4, 4],
        "未与任何存取线源桩连通",
        "斜角接触源桩的基段不算连通",
    );
    assert_issue(
        &diagonal_report,
        IssueSeverity::Error,
        IssueCode::Path,
        [4, 12],
        "仓库取货口(4,12) 背部未贴合已连通的存取线源桩或基段",
        "背部贴未连通基段的取货口应报错",
    );

    // 正面或侧面贴源桩都不满足“背部贴合”。
    let wrong_sides = BaseFactory {
        buildings: vec![
            place(BuildingId::WarehouseBusSource, [10, 7]), // 取货口正面（南）
            place(BuildingId::WarehouseUnloader, [10, 6]),
            place(BuildingId::WarehouseUnloader, [25, 20]),
            place(BuildingId::WarehouseBusSource, [28, 20]), // 取货口右侧
        ],
        ..BaseFactory::default()
    };
    let wrong_report = validate_factory(base, &wrong_sides).expect("校验应正常返回报告");
    for pos in [[10, 6], [25, 20]] {
        assert_issue(
            &wrong_report,
            IssueSeverity::Error,
            IssueCode::Path,
            pos,
            "背部未贴合已连通的存取线源桩或基段",
            "正面或侧面贴源桩的取货口应报错",
        );
    }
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

    let report = validate_factory(wuling_city, &factory).expect("静态校验调用应成功");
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
        validate_factory(wuling_city, &contract_factory).expect("统一预装契约校验不应返回 Err");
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
        aic_sim::compile_region(RegionId::Wuling, &[(wuling_city, &factory)]).is_err(),
        "非法预装物态的工厂在 compile_region 阶段即应被拒绝"
    );

    // 即使绕过静态校验向已编译设备注入非法 initial_items，SimWorld::new 也必须过滤，与读档恢复保持一致
    let clean_factory = BaseFactory {
        buildings: vec![
            place(BuildingId::TankLiquid, [6, 6]),
            place(BuildingId::TankGas, [10, 6]),
        ],
        ..BaseFactory::default()
    };
    let mut compiled = aic_sim::compile_region(RegionId::Wuling, &[(wuling_city, &clean_factory)])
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
        validate_factory(valley_hub, &extreme_factory).expect("极端坐标静态校验应平稳返回报告");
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

/// 精炼炉在不同运行模式下编译出各自声明的固态与流态槽位数量。
#[test]
fn machine_modes_compile_to_declared_slot_limits() {
    let wuling_city = CATALOG.base(RegionId::Wuling, "city").unwrap();

    let mut refining_normal = place(BuildingId::RefiningUnit, [6, 6]);
    refining_normal.mode = Some(aic_data::BuildingMode::Normal);
    let mut refining_liquid = place(BuildingId::RefiningUnit, [12, 6]);
    refining_liquid.mode = Some(aic_data::BuildingMode::Liquid);

    let factory = BaseFactory {
        buildings: vec![refining_normal, refining_liquid],
        ..BaseFactory::default()
    };
    let compiled = std::sync::Arc::new(
        aic_sim::compile_region(RegionId::Wuling, &[(wuling_city, &factory)])
            .expect("编译测试工厂应成功"),
    );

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
}

/// 热能池初始物品含两种燃料时，单燃料槽只保留第一种。
/// 校验预装物料（`initial_items`）在静态校验阶段即按统一缓冲容量模型拦截超限与多燃料抢单槽。
#[test]
fn initial_items_validation_enforces_slot_cap_and_slot_count() {
    let wuling_city = CATALOG.base(RegionId::Wuling, "city").unwrap();

    // 1. 精炼炉恰好装满 50 件合法；51 件超出单槽上限被静态校验拦截。
    let mut ok_refining = place(BuildingId::RefiningUnit, [20, 6]);
    ok_refining.initial_items.insert(ItemId::OriginiumOre, 50);
    let ok_report = validate_factory(
        wuling_city,
        &BaseFactory {
            buildings: vec![ok_refining],
            ..BaseFactory::default()
        },
    )
    .expect("静态校验应返回报告");
    assert!(
        ok_report.issues.iter().all(|e| e.code != IssueCode::Config),
        "恰好装满单槽上限 50 件的预装物料不应报配置错误：{:?}",
        ok_report.issues
    );

    let mut over_refining = place(BuildingId::RefiningUnit, [20, 6]);
    over_refining.initial_items.insert(ItemId::OriginiumOre, 51);
    let over_report = validate_factory(
        wuling_city,
        &BaseFactory {
            buildings: vec![over_refining],
            ..BaseFactory::default()
        },
    )
    .expect("静态校验应返回报告");
    assert!(
        over_report
            .issues
            .iter()
            .any(|e| e.code == IssueCode::Config && e.message.contains("超出单槽上限")),
        "精炼炉预装 51 件应被静态校验拦截：{:?}",
        over_report.issues
    );

    // 2. 热能池只有 1 个燃料槽，同时预装两种燃料必须在静态校验阶段报错，不得静默丢料。
    let mut thermal = place(BuildingId::ThermalBank, [26, 6]);
    thermal.initial_items.insert(ItemId::OriginiumOre, 30);
    thermal.initial_items.insert(ItemId::BatteryWulingHc, 10);
    let thermal_report = validate_factory(
        wuling_city,
        &BaseFactory {
            buildings: vec![thermal],
            ..BaseFactory::default()
        },
    )
    .expect("静态校验应返回报告");
    assert!(
        thermal_report
            .issues
            .iter()
            .any(|e| e.code == IssueCode::Config && e.message.contains("可用槽位数")),
        "热能池同时预装两种燃料应被静态校验拦截：{:?}",
        thermal_report.issues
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
    let partial = validate_factory(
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
    let exact = validate_factory(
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

    let pipe_through = validate_factory(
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

    let grounded_pipe_fitting = validate_factory(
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

/// 准入口的过滤物品是限速与定量的前提；管道限速为 6~60 的 6 倍数，定量仅传送带支持。
#[test]
fn validate_admission_controls_require_item_and_pipe_rate_bounds() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();
    let check = |b: aic_sim::BuildingPlacement| {
        validate_factory(
            base,
            &BaseFactory {
                buildings: vec![b],
                ..BaseFactory::default()
            },
        )
        .unwrap()
    };

    assert_clean(
        &check({
            let mut b = place(BuildingId::PipeAdmission, [4, 4]);
            b.item = Some(ItemId::Xiragen);
            b.rate = Some(60);
            b
        }),
        "已选过滤物品的 60/min 管道限速应合法",
    );
    assert_clean(
        &check({
            let mut b = place(BuildingId::BeltAdmission, [4, 4]);
            b.item = Some(ItemId::OriginiumOre);
            b.rate = Some(12);
            b.limit = Some(10);
            b
        }),
        "已选过滤物品的传送带限速与定量应合法",
    );

    let no_item_rate = check({
        let mut b = place(BuildingId::PipeAdmission, [4, 4]);
        b.rate = Some(60);
        b
    });
    assert_issue(
        &no_item_rate,
        IssueSeverity::Error,
        IssueCode::Config,
        [4, 4],
        "必须先选择过滤物品才能启用限速",
        "未选择过滤物品时不应启用限速",
    );
    let no_item_limit = check({
        let mut b = place(BuildingId::BeltAdmission, [4, 4]);
        b.limit = Some(5);
        b
    });
    assert_issue(
        &no_item_limit,
        IssueSeverity::Error,
        IssueCode::Config,
        [4, 4],
        "必须先选择过滤物品才能启用定量通行",
        "未选择过滤物品时不应启用定量",
    );
    for bad_rate in [0, 4, 18 + 1, 62] {
        let report = check({
            let mut b = place(BuildingId::PipeAdmission, [4, 4]);
            b.item = Some(ItemId::Xiragen);
            b.rate = Some(bad_rate);
            b
        });
        assert!(
            !report.is_valid(),
            "管道限速 {bad_rate} 超出 6~60 的 6 倍数范围应报错：{:?}",
            report.errors()
        );
    }
    for bad_rate in [0, 5, 13, 36] {
        let report = check({
            let mut b = place(BuildingId::BeltAdmission, [4, 4]);
            b.item = Some(ItemId::OriginiumOre);
            b.rate = Some(bad_rate);
            b
        });
        assert!(
            !report.is_valid(),
            "传送带限速 {bad_rate} 超出 6~30 的 6 倍数范围应报错：{:?}",
            report.errors()
        );
    }
    let pipe_limit = check({
        let mut b = place(BuildingId::PipeAdmission, [4, 4]);
        b.item = Some(ItemId::Xiragen);
        b.limit = Some(5);
        b
    });
    assert_issue(
        &pipe_limit,
        IssueSeverity::Error,
        IssueCode::Config,
        [4, 4],
        "不支持定量上限配置",
        "管道准入口不应支持定量上限",
    );
}

/// 管道外部供料须贴边且由外向内；暗管出口不要求贴边，配置外部供料本身不能省略过滤物品。
#[test]
fn validate_pipe_external_supply_requires_inward_boundary_but_conduit_is_exempt() {
    let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();
    let check = |b: aic_sim::BuildingPlacement| {
        validate_factory(
            base,
            &BaseFactory {
                buildings: vec![b],
                ..BaseFactory::default()
            },
        )
        .unwrap()
    };
    let mut boundary_ok = place(BuildingId::PipeAdmission, [4, 0]);
    boundary_ok.item = Some(ItemId::Xiragen);
    boundary_ok.source = Some(ItemId::Xiragen);
    assert_clean(&check(boundary_ok), "上边界朝外的管道准入口应可外部供料");

    let mut interior = place(BuildingId::PipeAdmission, [4, 4]);
    interior.item = Some(ItemId::Xiragen);
    interior.source = Some(ItemId::Xiragen);
    assert_issue(
        &check(interior),
        IssueSeverity::Error,
        IssueCode::Config,
        [4, 4],
        "外部供料仅允许贴边且由外向内接入",
        "场内管道准入口不应允许外部供料",
    );

    let mut reversed = place(BuildingId::PipeAdmission, [4, 0]);
    reversed.rot = 180;
    reversed.item = Some(ItemId::Xiragen);
    reversed.source = Some(ItemId::Xiragen);
    assert_issue(
        &check(reversed),
        IssueSeverity::Error,
        IssueCode::Config,
        [4, 0],
        "外部供料仅允许贴边且由外向内接入",
        "贴边但朝内的管道准入口不应允许外部供料",
    );

    let mut conduit = place(BuildingId::ConduitOutlet, [10, 10]);
    conduit.source = Some(ItemId::WaterClean);
    assert_clean(&check(conduit), "暗管出口在场内也应允许外部供料");

    let mut no_item = place(BuildingId::PipeAdmission, [4, 0]);
    no_item.source = Some(ItemId::Xiragen);
    assert_issue(
        &check(no_item),
        IssueSeverity::Error,
        IssueCode::Config,
        [4, 0],
        "必须先选择过滤物品才能配置外部供料",
        "管道准入口未选择过滤物品时不应配置外部供料",
    );
}
