//! `aic-planner` 端到端集成测试基准（覆盖四号谷地与武陵全部核心机制）。

use aic_data::{BuildingId, ItemId, RecipeId, RegionId};
use aic_planner::{PlanError, PlanRequest, PlanTarget, plan};

fn assert_close(actual: f64, expected: f64, msg: &str) {
    assert!(
        (actual - expected).abs() < 1e-4,
        "{msg}：期望 {expected}，实测 {actual}"
    );
}

#[test]
fn wuling_forge_cap_fallback_and_activation() {
    let req = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::Xiranite,
            rate_per_min: 540.0,
        }],
    );
    let res = plan(&req).expect("武陵 540/min 息壤规划应当成功");

    // 1. 天有洪炉严格截断在 16 台（480/min），缺口 60/min 自动回退至固气转化机（2 台）。
    let forge = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::XiraniteFromCarbon)
        .expect("应启用天有洪炉（碳块·惰气）");
    assert_close(forge.machines, 16.0, "天有洪炉台数");

    let trans = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::XiraniteFromXiragen)
        .expect("触顶后应回退启用固气转化机");
    assert_close(trans.machines, 2.0, "固气转化机台数");
    assert_eq!(trans.actual_machines, 2);

    // 2. 固气转化机工艺消耗 60/min + 激活消耗 2*6 = 12/min → 总息壤气 72/min。
    let xiragen = res
        .resources
        .iter()
        .find(|r| r.item == ItemId::Xiragen)
        .expect("应汇总息壤气消耗");
    assert_close(xiragen.rate_per_min, 72.0, "息壤气总消耗（含激活口）");

    // 3. 16 台天有洪炉需要 16 / 4 = 4 座气体散布机，维持消耗 24/min 惰气。
    let inergen = res
        .resources
        .iter()
        .find(|r| r.item == ItemId::Inergen)
        .expect("应汇总惰气消耗");
    assert_close(inergen.rate_per_min, 24.0, "惰气维持总消耗");

    let disperser = res
        .bom
        .iter()
        .find(|b| b.building == BuildingId::GasDispersingUnit)
        .expect("BOM 应包含气体散布机");
    assert_eq!(disperser.actual_count, 4);
}

#[test]
fn wuling_xircon_effluent_byproduct_recycle_loop() {
    let req = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::ScWulingBattery,
            rate_per_min: 6.0,
        }],
    );
    let res = plan(&req).expect("中容武陵电池规划应当成功");

    // 6/min 中容武陵电池 → 30/min 壤晶 → 60/min 壤晶废液：
    // 反应池产 48/min 壤晶废液 + 48/min 惰性壤晶废液 → 提纯机回收 48/min 惰性废液产 12/min 壤晶废液 + 12/min 清水。
    let mix = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::MixXirconEffluent)
        .expect("应包含反应池合成壤晶废液");
    assert_close(mix.machines, 1.6, "反应池（壤晶废液）台数");

    let purify = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::PurifyXirconEffluent)
        .expect("应包含提纯机回收惰性壤晶废液");
    assert_close(purify.machines, 0.4, "提纯机台数");

    // 惰性壤晶废液应 100% 回收，无盈余。
    assert!(
        !res.byproducts
            .iter()
            .any(|b| b.item == ItemId::InertXirconEffluent),
        "惰性壤晶废液应被提纯机完全回收"
    );
}

#[test]
fn wuling_equiranite_self_return_and_bipolar_forge() {
    let req = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::HcWulingBattery,
            rate_per_min: 6.0,
        }],
    );
    let res = plan(&req).expect("高容武陵电池规划应当成功");

    // 30/min 衡息壤 → 2阶阵列·衡 (4.8/min/格) 需 6.25 格，扣除 20% 返料后净息壤需求仍为 30/min（1 台天有洪炉）。
    let array = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::FormEquiraniteT2)
        .expect("应使用 2阶阵列·衡");
    assert_close(array.machines, 6.25, "2阶阵列·衡格数");

    let forge = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::XiraniteFromCarbon)
        .expect("净息壤应由天有洪炉产出");
    assert_close(forge.machines, 1.0, "扣除 20% 自返料后天有洪炉应恰好为 1.0 台");

    // 2阶阵列·衡 1 个投影区需要 2 明 + 2 晦 = 2 座分影明晦炉（12/min 息壤气）。
    let bipolar = res
        .bom
        .iter()
        .find(|b| b.building == BuildingId::BipolarForgeOfLuminance)
        .expect("应配置分影明晦炉");
    assert_eq!(bipolar.actual_count, 2);

    let xiragen = res
        .resources
        .iter()
        .find(|r| r.item == ItemId::Xiragen)
        .expect("分影明晦炉应消耗息壤气");
    assert_close(xiragen.rate_per_min, 12.0, "息壤气维持消耗");
}

#[test]
fn wuling_bright_cuprium_turbid_gas_recycle() {
    let mut req = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::ClearBrightCupriumGas,
            rate_per_min: 60.0,
        }],
    );
    // 禁用固气转化反推，验证气体反应炉 + 提纯机 100% 回收浊型辉铜气闭环。
    req.disabled_recipes
        .insert(RecipeId::ClearBrightCupriumGasFromSolid);

    let res = plan(&req).expect("清型辉铜气闭环规划应当成功");
    let reactor = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::ReactBrightCupriumGas)
        .expect("应启用气体反应炉");
    // 气体反应炉单台产 30/min 清 + 30/min 浊 → 提纯机(单台吞60/min浊产60/min清)运行 0.5 台 → 总产 60/min 清。
    assert_close(reactor.machines, 1.0, "气体反应炉台数");

    let purify = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::PurifyClearBrightCupriumGas)
        .expect("应启用提纯机回收浊型辉铜气");
    assert_close(purify.machines, 0.5, "提纯机回收台数");

    assert!(
        !res.byproducts
            .iter()
            .any(|b| b.item == ItemId::TurbidBrightCupriumGas),
        "浊型辉铜气应被提纯机完全回收"
    );
}

#[test]
fn valley_iv_blocks_pipes_and_falls_back_carbon_to_sandleaf() {
    // 1. 四号谷地不支持管道与息壤系，请求高容武陵电池应报错。
    let bad_req = PlanRequest::new(
        RegionId::ValleyIv,
        vec![PlanTarget {
            item: ItemId::HcWulingBattery,
            rate_per_min: 6.0,
        }],
    );
    let err = plan(&bad_req).expect_err("四号谷地不应允许生产高容武陵电池");
    assert!(matches!(err, PlanError::NoAvailableRecipe { .. }));

    // 2. 四号谷地请求碳块时应自动跳过需要水培的锦草路线，落到砂叶路线（含砂叶↔种子 2x 闭环）。
    let carbon_req = PlanRequest::new(
        RegionId::ValleyIv,
        vec![PlanTarget {
            item: ItemId::Carbon,
            rate_per_min: 60.0,
        }],
    );
    let res = plan(&carbon_req).expect("四号谷地碳块规划应当成功");
    assert!(
        res.recipes
            .iter()
            .any(|r| r.recipe == RecipeId::RefineCarbonFromSandleaf),
        "四号谷地碳块应自动选用砂叶路线"
    );
    let plant = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::PlantSandleaf)
        .expect("应包含种植砂叶");
    assert_close(plant.machines, 4.0, "60/min 净砂叶需 4 台种植机（120/min 毛产）");
    let seed = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::PickSandleafSeed)
        .expect("应包含采种砂叶");
    assert_close(seed.machines, 2.0, "60/min 净砂叶需 2 台采种机");
}

#[test]
fn valley_iv_graduation_blueprint_fits_all_resource_caps() {
    let req = PlanRequest::new(
        RegionId::ValleyIv,
        vec![
            PlanTarget {
                item: ItemId::HcValleyBattery,
                rate_per_min: 18.0,
            },
            PlanTarget {
                item: ItemId::BuckCapsuleA,
                rate_per_min: 18.0,
            },
            PlanTarget {
                item: ItemId::BuckCapsule,
                rate_per_min: 24.0,
            },
        ],
    );
    let res = plan(&req).expect("四号谷地毕业产线规划应当成功");
    assert!(
        res.resources.iter().all(|r| !r.exceeded),
        "四号谷地毕业产线不应超过任何矿脉上限"
    );

    let orig = res
        .resources
        .iter()
        .find(|r| r.item == ItemId::OriginiumOre)
        .unwrap();
    let ferr = res
        .resources
        .iter()
        .find(|r| r.item == ItemId::FerriumOre)
        .unwrap();
    let amet = res
        .resources
        .iter()
        .find(|r| r.item == ItemId::AmethystOre)
        .unwrap();
    assert_close(orig.rate_per_min, 540.0, "源矿消耗");
    assert_close(ferr.rate_per_min, 1080.0, "蓝铁矿消耗");
    assert_close(amet.rate_per_min, 240.0, "紫晶矿消耗");
}

#[test]
fn custom_recipe_override_and_cycle_divergence_detection() {
    // 1. 合法覆写：禁用碳块+惰气路线，强制息壤走稳定碳块。
    let mut req = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::Xiranite,
            rate_per_min: 30.0,
        }],
    );
    req.disabled_recipes.insert(RecipeId::XiraniteFromCarbon);
    let res = plan(&req).expect("禁用碳块·惰气后应成功回退至稳定碳块");
    assert!(
        res.recipes
            .iter()
            .any(|r| r.recipe == RecipeId::XiraniteFromStabilizedCarbon)
    );

    // 2. 非法覆写：把不产息壤的配方指定给息壤。
    let mut invalid_req = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::Xiranite,
            rate_per_min: 30.0,
        }],
    );
    invalid_req
        .recipe_overrides
        .insert(ItemId::Xiranite, vec![RecipeId::RefineFerrium]);
    assert!(matches!(
        plan(&invalid_req),
        Err(PlanError::InvalidRecipeOverride { .. })
    ));

    // 3. 人为构造 1:1 死循环（蓝铁块 <-> 蓝铁粉末），应报闭环不收敛错误。
    let mut cycle_req = PlanRequest::new(
        RegionId::ValleyIv,
        vec![PlanTarget {
            item: ItemId::Ferrium,
            rate_per_min: 30.0,
        }],
    );
    cycle_req
        .recipe_overrides
        .insert(ItemId::Ferrium, vec![RecipeId::RefineFerriumFromPowder]);
    assert!(matches!(
        plan(&cycle_req),
        Err(PlanError::CycleNotConverged { .. })
    ));
}
