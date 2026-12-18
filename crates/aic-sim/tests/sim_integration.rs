//! 武陵与四号谷地毕业基建多基地联合校验与 2Hz 离散仿真集成测试。

use std::path::{Path, PathBuf};

use aic_blueprint::Blueprint;
use aic_data::{CATALOG, ItemId, RegionId};
use aic_sim::{
    BaseFactory, FullWarehousePolicy, RegionSave, SimOptions, factory_validate, region_simulate,
};

fn blueprint_path(region: &str, zone: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("无法定位工作区根目录")
        .join("data")
        .join("blueprints")
        .join("builtin")
        .join(format!("{region}_{zone}.json"))
}

/// 按蓝图格式读取基地种子，并应用启动要求生成可仿真实体。
fn load_factory(region: &str, zone: &str) -> BaseFactory {
    let path = blueprint_path(region, zone);
    let blueprint = Blueprint::from_file(&path)
        .unwrap_or_else(|err| panic!("解析 {} 失败：{err}", path.display()));
    blueprint
        .to_test_factory()
        .unwrap_or_else(|err| panic!("装配 {} 失败：{err}", path.display()))
}

/// 校验武陵三座毕业基地蓝图通过静态校验且无告警。
#[test]
fn validate_all_three_wuling_graduation_bases() {
    for zone in ["city", "yinglongguan", "old_dam"] {
        let base = CATALOG
            .base(RegionId::Wuling, zone)
            .unwrap_or_else(|| panic!("未找到武陵基地：{zone}"));
        let blueprint = load_factory("wuling", zone);
        let report = factory_validate(base, &blueprint)
            .unwrap_or_else(|e| panic!("校验 {zone}.json 失败：{e}"));

        assert!(
            report.is_valid(),
            "基地 {zone} 静态校验存在错误：{:?}",
            report.errors()
        );
        assert!(
            report.warnings().is_empty(),
            "基地 {zone} 静态校验存在未预期告警：{:?}",
            report.warnings()
        );
    }
}

/// 校验武陵三基地毕业产线在真实随机运行下达到产量与资源目标。
#[test]
fn simulate_wuling_graduation_meets_stochastic_achievement_target() {
    let zones = ["city", "yinglongguan", "old_dam"];
    let blueprints: Vec<_> = zones
        .iter()
        .map(|&z| {
            (
                CATALOG.base(RegionId::Wuling, z).unwrap(),
                load_factory("wuling", z),
            )
        })
        .collect();
    let pairs: Vec<_> = blueprints.iter().map(|(b, bp)| (*b, bp)).collect();

    // 预热 40min（等待上区中容电池限量启动阀与高容热能池缓冲槽完全收敛）后统计 60min 稳态
    let report = region_simulate(
        RegionId::Wuling,
        &pairs,
        SimOptions {
            duration_secs: 100 * 60,
            warmup_secs: 40 * 60,
            warehouse_policy: FullWarehousePolicy::OutBeforeIn,
            ..SimOptions::default()
        },
    )
    .expect("武陵三基地联合仿真应成功完成");

    assert!(
        report.warnings.is_empty(),
        "武陵毕业基建稳态运行不应产生告警：{:?}",
        report.warnings
    );

    // 默认按真实概率运行；受分离芯缓冲限制，允许稳定产出低于理论满值，但达成率不得低于 95%。
    const MIN_ACHIEVEMENT: f64 = 0.95;
    let expected = [
        (ItemId::CupriumBrightCube, 60.0),
        (ItemId::CupkgLuminariteComponent, 30.0),
        (ItemId::CupkgHeavyIc, 30.0),
        (ItemId::CupriumScorchedComponent, 6.0),
        (ItemId::BatteryWulingHc, 6.0),
        (ItemId::BatteryWulingSc, 6.0),
        (ItemId::XiraniteHeavy, 60.0),
        (ItemId::CupriumScorchedPart, 18.0),
    ];
    for (item, target) in expected {
        let actual = report.item_stat(item).map_or(0.0, |s| s.produced_per_min);
        let achievement = actual / target;
        assert!(
            achievement >= MIN_ACHIEVEMENT,
            "「{}」稳态产出 {:.2}/min，仅达到理论目标 {:.2}/min 的 {:.2}%（要求至少 {:.0}%）",
            CATALOG.item(item).name,
            actual,
            target,
            achievement * 100.0,
            MIN_ACHIEVEMENT * 100.0,
        );
    }

    // 核验未爆仓时 6 组溢流销毁器均不误触发：电池、重息壤与灼铜零件净盈余全部进入共享总仓
    let sc = report.item_stat(ItemId::BatteryWulingSc).unwrap();
    assert!(
        sc.consumed_per_min < 0.05 && (sc.net_warehouse_per_min - 6.0).abs() < 0.2,
        "未爆仓时中容武陵电池不应进入溢流热能池：消耗={:.2}, 净入仓={:.2}",
        sc.consumed_per_min,
        sc.net_warehouse_per_min
    );
    let hc = report.item_stat(ItemId::BatteryWulingHc).unwrap();
    assert!(
        (hc.consumed_per_min - 3.0).abs() < 0.1 && (hc.net_warehouse_per_min - 3.0).abs() < 0.2,
        "未爆仓时高容武陵电池应仅由上区 2 台常驻热能池消耗 3/min：消耗={:.2}, 净入仓={:.2}",
        hc.consumed_per_min,
        hc.net_warehouse_per_min
    );
    assert!(
        (report.avg_power_generation - 13_000.0).abs() < 50.0,
        "未爆仓稳态发电应为 13000W（200W 核心 + 2×6400W 高容热能池），实测 {:.0}W",
        report.avg_power_generation
    );
    let xh = report.item_stat(ItemId::XiraniteHeavy).unwrap();
    assert!(
        (xh.consumed_per_min - 24.0).abs() < 0.2 && (xh.net_warehouse_per_min - 36.0).abs() < 0.2,
        "未爆仓时重息壤不应误入销毁反应池：消耗={:.2}, 净入仓={:.2}",
        xh.consumed_per_min,
        xh.net_warehouse_per_min
    );
    let csp = report.item_stat(ItemId::CupriumScorchedPart).unwrap();
    assert!(
        (csp.consumed_per_min - 6.0).abs() < 0.2 && (csp.net_warehouse_per_min - 12.0).abs() < 0.2,
        "未爆仓时灼铜零件不应误入销毁反应池：消耗={:.2}, 净入仓={:.2}",
        csp.consumed_per_min,
        csp.net_warehouse_per_min
    );

    // 核验源矿与赤铜矿均精确吃满 600/min，惰气精确 39/min；
    // 应龙关酸气散布机未接 6/min 限流准入口，按实机激活口 5 通道并行空烧规则消耗 30/min 沉积酸。
    for (item, expected_cons) in [
        (ItemId::OriginiumOre, 600.0),
        (ItemId::CupriumOre, 600.0),
        (ItemId::Inergen, 39.0),
        (ItemId::AcidPrecipitation, 30.0),
    ] {
        let actual = report.item_stat(item).map_or(0.0, |s| s.consumed_per_min);
        assert!(
            (actual - expected_cons).abs() < 0.2,
            "资源「{}」实测消耗 {:.2}/min 偏离理论值 {:.2}/min",
            CATALOG.item(item).name,
            actual,
            expected_cons
        );
    }
}

/// 校验武陵毕业线满仓时由溢流销毁接管，主线不死锁降产。
#[test]
fn simulate_wuling_graduation_full_warehouse_overflow_destroys_without_stall() {
    let zones = ["city", "yinglongguan", "old_dam"];
    let blueprints: Vec<_> = zones
        .iter()
        .map(|&z| {
            (
                CATALOG.base(RegionId::Wuling, z).unwrap(),
                load_factory("wuling", z),
            )
        })
        .collect();
    let pairs: Vec<_> = blueprints.iter().map(|(b, bp)| (*b, bp)).collect();

    // 调低单物品总仓上限至 250（高于单次 10s 采矿批次 100，不影响正常采矿），
    // 迫使电池、重息壤与灼铜零件迅速满仓并填满溢流器节点 2（300 格），压测 6 组溢流销毁器全自动防堵能力；
    // 稳态窗口取 4 小时（240m..480m），平滑反应池 102s 整批清槽边界离散波动
    let report = region_simulate(
        RegionId::Wuling,
        &pairs,
        SimOptions {
            duration_secs: 480 * 60,
            warmup_secs: 240 * 60,
            warehouse_cap_override: Some(250),
            warehouse_policy: FullWarehousePolicy::OutBeforeIn,
            ..SimOptions::default()
        },
    )
    .expect("满仓溢流压测应成功完成");

    // 满仓溢流状态下核心产线不发生死锁降产，真实概率波动下仍保持至少 95% 理论达成率。
    for (item, target) in [
        (ItemId::CupriumBrightCube, 60.0),
        (ItemId::CupkgLuminariteComponent, 30.0),
        (ItemId::CupkgHeavyIc, 30.0),
        (ItemId::BatteryWulingHc, 6.0),
        (ItemId::BatteryWulingSc, 6.0),
        (ItemId::XiraniteHeavy, 60.0),
        (ItemId::CupriumScorchedPart, 18.0),
    ] {
        let actual = report.item_stat(item).map_or(0.0, |s| s.produced_per_min);
        assert!(
            actual >= target * 0.95,
            "满仓压测下「{}」产出 {:.2}/min，低于理论目标 {:.2}/min 的 95%（存在爆仓卡线）",
            CATALOG.item(item).name,
            actual,
            target
        );
    }

    // 核验溢流销毁器已自动接管：电池满仓后被下区热能池全额烧掉，重息壤与灼铜零件被自动清空反应池全额销毁
    for (item, expected_cons) in [
        (ItemId::BatteryWulingHc, 6.0),
        (ItemId::BatteryWulingSc, 6.0),
        (ItemId::XiraniteHeavy, 60.0),
        (ItemId::CupriumScorchedPart, 18.0),
    ] {
        let st = report.item_stat(item);
        let actual = st.map_or(0.0, |s| s.consumed_per_min);
        assert!(
            actual >= expected_cons * 0.95 && actual <= expected_cons * 1.05,
            "满仓压测下「{}」消耗/销毁 {:.2}/min 偏离满额 {:.2}/min 超过 5%（详情：{st:?}）",
            CATALOG.item(item).name,
            actual,
            expected_cons
        );
    }
    assert!(
        (report.avg_power_generation - 38_600.0).abs() < 200.0,
        "满仓时双电池溢流热能池全开后发电应达 ~38600W，实测 {:.0}W",
        report.avg_power_generation
    );
}

/// 校验四号谷地四座基地蓝图通过静态校验且无告警。
#[test]
fn validate_all_four_valley_iv_bases() {
    for zone in ["hub", "pass", "originium_park", "power_plateau"] {
        let base = CATALOG
            .base(RegionId::ValleyIv, zone)
            .unwrap_or_else(|| panic!("未找到四号谷地基地：{zone}"));
        let blueprint = load_factory("valley_iv", zone);
        let report = factory_validate(base, &blueprint)
            .unwrap_or_else(|e| panic!("校验 {zone}.json 失败：{e}"));

        assert!(
            report.is_valid(),
            "基地 {zone} 静态校验存在错误：{:?}",
            report.errors()
        );
        assert!(
            report.warnings().is_empty(),
            "基地 {zone} 静态校验存在未预期告警：{:?}",
            report.warnings()
        );
    }
}

/// 校验四号谷地四基地联合仿真在稳态窗口达成目标产出。
#[test]
fn simulate_valley_iv_four_bases_hits_steady_targets() {
    let zones = ["hub", "pass", "originium_park", "power_plateau"];
    let blueprints: Vec<_> = zones
        .iter()
        .map(|&z| {
            (
                CATALOG.base(RegionId::ValleyIv, z).unwrap(),
                load_factory("valley_iv", z),
            )
        })
        .collect();
    let pairs: Vec<_> = blueprints.iter().map(|(b, bp)| (*b, bp)).collect();

    let report = region_simulate(
        RegionId::ValleyIv,
        &pairs,
        SimOptions {
            duration_secs: 100 * 60,
            warmup_secs: 40 * 60,
            warehouse_policy: FullWarehousePolicy::OutBeforeIn,
            ..SimOptions::default()
        },
    )
    .expect("四号谷地四基地联合仿真应成功完成");

    assert!(
        report.warnings.is_empty(),
        "四号谷地稳态运行不应产生告警：{:?}",
        report.warnings
    );

    // 核验全部成品与基建零件净入仓稳态速率
    for (item, target_net) in [
        (ItemId::CitromeCannedA, 18.0),
        (ItemId::CitromeCanned, 18.0),
        (ItemId::BatteryValleyHc, 6.0),
        (ItemId::IndustrialExplosive, 6.0),
        (ItemId::Origocrust, 30.0),
        (ItemId::FerriumPart, 30.0),
        (ItemId::CrystonPart, 15.0),
        (ItemId::SteelPart, 15.0),
    ] {
        let actual = report
            .item_stat(item)
            .map_or(0.0, |s| s.net_warehouse_per_min);
        assert!(
            (actual - target_net).abs() < 0.2,
            "「{}」稳态净入仓 {:.2}/min 偏离目标 {:.2}/min",
            CATALOG.item(item).name,
            actual,
            target_net
        );
    }

    // 核验紫晶矿与蓝铁矿均 100% 吃满，源矿消耗 480/min，6 座热能池满载发电 6800W
    for (item, expected_cons) in [
        (ItemId::OriginiumOre, 480.0),
        (ItemId::AmethystOre, 240.0),
        (ItemId::FerriumOre, 1080.0),
    ] {
        let actual = report.item_stat(item).map_or(0.0, |s| s.consumed_per_min);
        assert!(
            (actual - expected_cons).abs() < 0.2,
            "资源「{}」实测消耗 {:.2}/min 偏离理论值 {:.2}/min",
            CATALOG.item(item).name,
            actual,
            expected_cons
        );
    }
    assert!(
        (report.avg_power_generation - 6800.0).abs() < 50.0,
        "稳态发电应为 6800W（200W 核心 + 6×1100W 高容谷地电池热能池），实测 {:.0}W",
        report.avg_power_generation
    );
}

/// 校验保存检查点后恢复运行，结果与连续推演逐项一致。
#[test]
fn save_checkpoint_resume_matches_continuous_run_exactly() {
    let zones = ["city", "yinglongguan", "old_dam"];
    let loaded: Vec<_> = zones
        .iter()
        .map(|&z| {
            (
                CATALOG.base(RegionId::Wuling, z).unwrap(),
                load_factory("wuling", z),
            )
        })
        .collect();
    let pairs: Vec<_> = loaded.iter().map(|(b, f)| (*b, f)).collect();
    let initial_save = RegionSave::from_bases(RegionId::Wuling, &pairs);

    // 路线 A：直接连续推进 20 分钟
    let (_, save_full) = initial_save
        .simulate(SimOptions {
            duration_secs: 20 * 60,
            warmup_secs: 0,
            warehouse_policy: FullWarehousePolicy::OutBeforeIn,
            ..SimOptions::default()
        })
        .expect("连续仿真应成功");

    // 路线 B：先推进 8 分钟，经 JSON 序列化/反序列化落盘往返后再续跑 12 分钟
    let (_, save_mid) = initial_save
        .simulate(SimOptions {
            duration_secs: 8 * 60,
            warmup_secs: 0,
            warehouse_policy: FullWarehousePolicy::OutBeforeIn,
            ..SimOptions::default()
        })
        .expect("第一段仿真应成功");
    let json = save_mid
        .to_json_pretty(Path::new("mid.save.json"))
        .expect("序列化中间存档应成功");
    let reloaded = RegionSave::from_json_str(&json, Path::new("mid.save.json"))
        .expect("反序列化中间存档应成功");
    let (rep_p2, save_resumed) = reloaded
        .simulate(SimOptions {
            duration_secs: 12 * 60,
            warmup_secs: 0,
            warehouse_policy: FullWarehousePolicy::OutBeforeIn,
            ..SimOptions::default()
        })
        .expect("第二段续跑仿真应成功");

    assert!(
        rep_p2.warnings.is_empty(),
        "无编辑存档续跑不应产生任何恢复告警：{:?}",
        rep_p2.warnings
    );
    assert_eq!(rep_p2.duration_secs, 12 * 60);
    assert_eq!(rep_p2.world_secs, 20 * 60);
    assert_eq!(
        save_full.warehouse, save_resumed.warehouse,
        "分段存档续跑后的共享总仓库存应与连续推进 100% 一致"
    );
    assert_eq!(
        save_full.runtime, save_resumed.runtime,
        "分段存档续跑后的完整世界运行态快照应与连续推进 100% 逐字段等价"
    );
}

/// 校验预热只影响统计窗口，不改变世界运行状态。
#[test]
fn warmup_only_affects_report_window_not_world_state() {
    let zones = ["hub", "pass", "originium_park", "power_plateau"];
    let loaded: Vec<_> = zones
        .iter()
        .map(|&z| {
            (
                CATALOG.base(RegionId::ValleyIv, z).unwrap(),
                load_factory("valley_iv", z),
            )
        })
        .collect();
    let pairs: Vec<_> = loaded.iter().map(|(b, f)| (*b, f)).collect();
    let initial_save = RegionSave::from_bases(RegionId::ValleyIv, &pairs);

    let (rep_no_warmup, save_no_warmup) = initial_save
        .simulate(SimOptions {
            duration_secs: 15 * 60,
            warmup_secs: 0,
            ..SimOptions::default()
        })
        .expect("无预热仿真应成功");
    let (rep_with_warmup, save_with_warmup) = initial_save
        .simulate(SimOptions {
            duration_secs: 15 * 60,
            warmup_secs: 5 * 60,
            ..SimOptions::default()
        })
        .expect("带预热仿真应成功");

    assert_eq!(rep_no_warmup.measure_secs, 15 * 60);
    assert_eq!(rep_with_warmup.measure_secs, 10 * 60);
    assert_eq!(save_no_warmup.warehouse, save_with_warmup.warehouse);
    assert_eq!(save_no_warmup.runtime, save_with_warmup.runtime);
}

/// 校验武陵毕业线含随机清型辉铜气分支时长期运行稳定。
#[test]
fn simulate_wuling_graduation_stochastic_bright_cuprium_stays_stable() {
    let zones = ["city", "yinglongguan", "old_dam"];
    let blueprints: Vec<_> = zones
        .iter()
        .map(|&z| {
            (
                CATALOG.base(RegionId::Wuling, z).unwrap(),
                load_factory("wuling", z),
            )
        })
        .collect();
    let pairs: Vec<_> = blueprints.iter().map(|(b, bp)| (*b, bp)).collect();

    // 使用真实 50% 清型×2 / 50% 浊型×2 概率分支，对不同随机序列做武陵毕业三基地联合压测。
    for seed in [7, 42, 2026] {
        let report = region_simulate(
            RegionId::Wuling,
            &pairs,
            SimOptions {
                duration_secs: 160 * 60,
                warmup_secs: 40 * 60,
                warehouse_policy: FullWarehousePolicy::OutBeforeIn,
                stochastic_seed: seed,
                ..SimOptions::default()
            },
        )
        .expect("武陵随机分支仿真应成功完成");

        assert!(
            report.warnings.is_empty(),
            "随机分支稳态运行不应产生告警：{:?}",
            report.warnings
        );
        let cube = report
            .item_stat(ItemId::CupriumBrightCube)
            .map_or(0.0, |s| s.produced_per_min);
        assert!(
            (60.0 * 0.95..=60.0 * 1.05).contains(&cube),
            "种子 {seed} 下辉铜亮块稳态产出仅 {cube:.2}/min，低于理论目标的 95%"
        );
    }
}
