//! 武陵毕业基建（武陵城 + 应龙关 + 旧水坝）三基地联合校验与 2Hz 离散仿真集成测试。

use std::path::PathBuf;

use aic_data::{CATALOG, ItemId, RegionId};
use aic_sim::{
    BaseLayout, FullWarehousePolicy, SimOptions, region_simulate, layout_validate,
};

fn layout_path(zone: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("layouts")
        .join("wuling")
        .join(format!("{zone}.json"))
}

#[test]
fn validate_all_three_wuling_graduation_bases() {
    for zone in ["city", "yinglongguan", "old_dam"] {
        let base = CATALOG
            .base(RegionId::Wuling, zone)
            .unwrap_or_else(|| panic!("未找到武陵基地：{zone}"));
        let layout = BaseLayout::from_file(&layout_path(zone))
            .unwrap_or_else(|e| panic!("解析 {zone}.json 失败：{e}"));
        let report = layout_validate(base, &layout)
            .unwrap_or_else(|e| panic!("校验 {zone}.json 失败：{e}"));

        assert!(
            report.is_valid(),
            "基地 {zone} 静态校验存在错误：{:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "基地 {zone} 静态校验存在未预期告警：{:?}",
            report.warnings
        );
    }
}

#[test]
fn simulate_wuling_graduation_hits_full_theoretical_targets() {
    let zones = ["city", "yinglongguan", "old_dam"];
    let layouts: Vec<_> = zones
        .iter()
        .map(|&z| {
            (
                CATALOG.base(RegionId::Wuling, z).unwrap(),
                BaseLayout::from_file(&layout_path(z)).unwrap(),
            )
        })
        .collect();
    let pairs: Vec<_> = layouts.iter().map(|(b, l)| (*b, l)).collect();

    let report = region_simulate(
        RegionId::Wuling,
        &pairs,
        SimOptions {
            duration_secs: 3600,
            warmup_secs: 600,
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

    // 核验全部 8 项毕业最终目标与控产中间产物均精确达标（误差 < 0.2/min）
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
        assert!(
            (actual - target).abs() < 0.2,
            "「{}」稳态产出 {:.2}/min 偏离理论目标 {:.2}/min",
            CATALOG.item(item).name,
            actual,
            target
        );
    }

    // 核验源矿与赤铜矿均精确吃满 600/min，惰气精确 39/min，沉积酸精确 6/min
    for (item, expected_cons) in [
        (ItemId::OriginiumOre, 600.0),
        (ItemId::CupriumOre, 600.0),
        (ItemId::Inergen, 39.0),
        (ItemId::AcidPrecipitation, 6.0),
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
