//! `aic-planner` 端到端集成测试基准（覆盖四号谷地与武陵全部核心机制）。

use aic_data::{BuildingId, ItemId, RecipeId, RegionId};
use aic_planner::{CustomCompositeRecipe, PlanError, PlanRequest, PlanTarget, ProcessId, plan};

fn assert_close(actual: f64, expected: f64, msg: &str) {
    assert!(
        (actual - expected).abs() < 1e-4,
        "{msg}：期望 {expected}，实测 {actual}"
    );
}

/// 校验武陵天有洪炉触顶后回退固气转化，并汇总激活与环境维持消耗。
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
    assert_close(forge.workload.exact(), 16.0, "天有洪炉台数");

    let trans = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::XiraniteFromXiragen)
        .expect("触顶后应回退启用固气转化机");
    assert_close(trans.workload.exact(), 2.0, "固气转化机台数");
    assert_eq!(trans.workload.actual_machines().unwrap(), 2);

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

/// 校验中容武陵电池的壤晶废液经提纯回收并闭合产出账本。
#[test]
fn wuling_xircon_effluent_byproduct_recycle_loop() {
    let req = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::BatteryWulingSc,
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
    assert_close(mix.workload.exact(), 1.6, "反应池（壤晶废液）台数");

    let purify = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::PurifyXirconEffluent)
        .expect("应包含提纯机回收惰性壤晶废液");
    assert_close(purify.workload.exact(), 0.4, "提纯机台数");

    // 惰性壤晶废液应 100% 回收，无盈余。
    assert!(
        !res.byproducts
            .iter()
            .any(|b| b.item == ItemId::XirconEffluentInert),
        "惰性壤晶废液应被提纯机完全回收"
    );
}

/// 校验衡息壤自返料与分影明晦炉阵列成对配置的规划结果。
#[test]
fn wuling_equiranite_self_return_and_bipolar_forge() {
    let req = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::BatteryWulingHc,
            rate_per_min: 6.0,
        }],
    );
    let res = plan(&req).expect("高容武陵电池规划应当成功");

    // 30/min 衡息壤 → 2阶阵列·衡 (4.8/min/格, 80% 转化 + 20% 返料) 需 6.25 格（1.25 带），扣除返料后净息壤需求仍为 30/min（1 台天有洪炉）。
    let array = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::FormEquiraniteT2)
        .expect("应默认使用 2阶阵列·衡");
    assert_close(array.workload.exact(), 6.25, "2阶阵列·衡格数");
    assert_eq!(
        array.workload.discrete_belts(),
        Some(2),
        "6.25 格应按整带向上取整为 2 条"
    );

    let forge = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::XiraniteFromCarbon)
        .expect("净息壤应由天有洪炉产出");
    assert_close(
        forge.workload.exact(),
        1.0,
        "扣除 20% 自返料后天有洪炉应恰好为 1.0 台",
    );

    // 2阶阵列·衡 1 个阵列区需要 2 明 + 2 晦；单台分影明晦炉的两片阵列无法落在同一区，
    // 因此需要 4 台（共消耗 24/min 息壤气）。阵列本身不混入实体设备清单。
    assert!(
        res.bom
            .iter()
            .all(|b| b.building != BuildingId::ArrayEquilibriumT2),
        "阵列传送带区域不应计入实体设备清单"
    );
    assert_eq!(res.formation_lanes.len(), 1);
    assert_close(res.formation_lanes[0].exact_cells, 6.25, "2阶衡直穿格数");
    assert_eq!(res.formation_lanes[0].discrete_belts, 2);
    assert_eq!(res.formation_lanes[0].min_zones, 1);
    assert_close(
        res.formation_lanes[0].continuous_belts,
        1.25,
        "2阶衡连续过带数",
    );
    assert_eq!(res.formation_lanes[0].formation_units, 4);

    let bipolar = res
        .bom
        .iter()
        .find(|b| b.building == BuildingId::ForgeOfLuminanceBipolar)
        .expect("应配置分影明晦炉");
    assert_eq!(bipolar.actual_count, 4);

    let xiragen = res
        .resources
        .iter()
        .find(|r| r.item == ItemId::Xiragen)
        .expect("分影明晦炉应消耗息壤气");
    assert_close(xiragen.rate_per_min, 24.0, "息壤气维持消耗");

    // 单个 4 阶明阵列区有 4 层阵列，无法跨区复用，需 4 座分影明晦炉。
    let light_only = plan(&PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::Luminarite,
            rate_per_min: 150.0,
        }],
    ))
    .expect("纯明状息壤规划应成功");
    let light_bipolar = light_only
        .bom
        .iter()
        .find(|b| b.building == BuildingId::ForgeOfLuminanceBipolar)
        .expect("应配置分影明晦炉");
    assert_eq!(light_bipolar.actual_count, 4);
}

/// 校验双极炉不可用时规划器回退单侧明晦炉提供对应投影。
#[test]
fn wuling_single_side_forge_serves_projection_when_bipolar_is_unavailable() {
    let mut req = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::Luminarite,
            rate_per_min: 60.0,
        }],
    );
    req.building_limit_overrides
        .insert(BuildingId::ForgeOfLuminanceBipolar, Some(0));

    let res = plan(&req).expect("分影明晦炉受限时应回退到明晦炉提供阵列");
    assert!(
        res.bom
            .iter()
            .all(|b| b.building != BuildingId::ForgeOfLuminanceBipolar),
        "分影明晦炉上限为 0 时不应进入设备清单"
    );
    let single = res
        .bom
        .iter()
        .find(|b| b.building == BuildingId::ForgeOfLuminance)
        .expect("应由明晦炉提供阵列");
    assert!(single.actual_count > 0, "明晦炉台数应为正");
    let xiragen = res
        .resources
        .iter()
        .find(|r| r.item == ItemId::Xiragen)
        .expect("明晦炉应消耗息壤气");
    assert_close(
        xiragen.rate_per_min,
        6.0 * f64::from(single.actual_count),
        "明晦炉每台应按 6/min 消耗息壤气",
    );
}

/// 校验禁用固气路线后清浊辉铜气经反应与提纯闭环回收。
#[test]
fn wuling_bright_cuprium_turbid_gas_recycle() {
    let mut req = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::CupriumBrightGasClear,
            rate_per_min: 60.0,
        }],
    );
    // 禁用固气转化反推，验证气体反应炉 + 提纯机 100% 回收浊型辉铜气闭环。
    req.disabled_recipes
        .insert(RecipeId::ClearBrightCupriumGasFromSolid.into());

    let res = plan(&req).expect("清型辉铜气闭环规划应当成功");
    let reactor = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::ReactBrightCupriumGas)
        .expect("应启用气体反应炉");
    // 气体反应炉单台产 30/min 清 + 30/min 浊 → 提纯机(单台吞60/min浊产60/min清)运行 0.5 台 → 总产 60/min 清。
    assert_close(reactor.workload.exact(), 1.0, "气体反应炉台数");

    let purify = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::PurifyClearBrightCupriumGas)
        .expect("应启用提纯机回收浊型辉铜气");
    assert_close(purify.workload.exact(), 0.5, "提纯机回收台数");

    assert!(
        !res.byproducts
            .iter()
            .any(|b| b.item == ItemId::CupriumBrightGasTurbid),
        "浊型辉铜气应被提纯机完全回收"
    );
}

/// 校验四号谷地不支持管道与息壤时规划器拒绝并用砂叶碳路线替代。
#[test]
fn valley_iv_blocks_pipes_and_falls_back_carbon_to_sandleaf() {
    // 1. 四号谷地不支持管道与息壤系，请求高容武陵电池应报错。
    let bad_req = PlanRequest::new(
        RegionId::ValleyIv,
        vec![PlanTarget {
            item: ItemId::BatteryWulingHc,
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
    assert_close(
        plant.workload.exact(),
        4.0,
        "60/min 净砂叶需 4 台种植机（120/min 毛产）",
    );
    let seed = res
        .recipes
        .iter()
        .find(|r| r.recipe == RecipeId::PickSandleafSeed)
        .expect("应包含采种砂叶");
    assert_close(seed.workload.exact(), 2.0, "60/min 净砂叶需 2 台采种机");
}

/// 校验四号谷地毕业蓝图资源消耗全部处于地区上限内。
#[test]
fn valley_iv_graduation_blueprint_fits_all_resource_caps() {
    let req = PlanRequest::new(
        RegionId::ValleyIv,
        vec![
            PlanTarget {
                item: ItemId::BatteryValleyHc,
                rate_per_min: 18.0,
            },
            PlanTarget {
                item: ItemId::CitromeCannedA,
                rate_per_min: 18.0,
            },
            PlanTarget {
                item: ItemId::CitromeCanned,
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

/// 校验合法配方覆写生效，并拦截无解的自循环配方图。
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
    req.disabled_recipes
        .insert(RecipeId::XiraniteFromCarbon.into());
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
        .insert(ItemId::Xiranite, vec![RecipeId::RefineFerrium.into()]);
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
    cycle_req.recipe_overrides.insert(
        ItemId::Ferrium,
        vec![RecipeId::RefineFerriumFromPowder.into()],
    );
    assert!(matches!(
        plan(&cycle_req),
        Err(PlanError::CycleNotConverged { .. })
    ));
}

/// 校验武陵毕业规划各关键物品稳态产出、内部消耗与净产出守恒。
#[test]
fn wuling_graduation_steady_state_item_flows_conserve() {
    let mut req = PlanRequest::new(
        RegionId::Wuling,
        vec![
            PlanTarget {
                item: ItemId::BatteryWulingHc,
                rate_per_min: 6.0,
            },
            PlanTarget {
                item: ItemId::BatteryWulingSc,
                rate_per_min: 6.0,
            },
            PlanTarget {
                item: ItemId::CupriumBrightCube,
                rate_per_min: 60.0,
            },
            PlanTarget {
                item: ItemId::CupkgLuminariteComponent,
                rate_per_min: 30.0,
            },
            PlanTarget {
                item: ItemId::CupkgHeavyIc,
                rate_per_min: 30.0,
            },
            PlanTarget {
                item: ItemId::CupriumScorchedComponent,
                rate_per_min: 6.0,
            },
        ],
    );
    req.production_targets
        .insert(ItemId::CupriumScorchedPart, 18.0);
    req.production_targets.insert(ItemId::XiraniteHeavy, 60.0);
    req.recipe_overrides.insert(
        ItemId::CupriumBright,
        vec![RecipeId::BrightCupriumFromGas.into()],
    );
    let res = plan(&req).expect("武陵毕业产线应成功收敛");
    assert!(
        res.resources.iter().all(|r| !r.exceeded),
        "默认规划不应超出地区资源上限：{:?}",
        res.resources
            .iter()
            .filter(|r| r.exceeded)
            .collect::<Vec<_>>()
    );

    let emitter_count = |label: &str| {
        res.formation_allocations
            .iter()
            .find(|allocation| allocation.label == label)
            .unwrap_or_else(|| panic!("缺少 {label} 环境分配"))
            .emitter_count
    };
    assert_eq!(emitter_count("明阵"), 8, "3 个明阵串链应计 8 台");
    assert_eq!(emitter_count("晦阵"), 8, "3 个晦阵串链应计 8 台");
    assert_eq!(emitter_count("衡阵"), 4, "2 个 2 阶衡阵串链应计 4 台");

    // 校验关键中间产物与最终产物的稳态产出/消耗/自返料守恒。
    let find_flow = |id: ItemId| {
        res.items
            .iter()
            .find(|f| f.item == id)
            .unwrap_or_else(|| panic!("物品稳态表缺少 {:?}", id))
    };

    let xiranite = find_flow(ItemId::Xiranite);
    assert_close(xiranite.production_per_min, 489.0, "息壤稳态总产出");
    assert_close(
        xiranite.internal_consumption_per_min,
        489.0,
        "息壤稳态内部消耗",
    );
    assert_close(xiranite.net_output_per_min, 0.0, "息壤净产应为 0");
    assert_close(xiranite.self_return_per_min, 22.5, "息壤 2阶衡阵列自返料");

    let cuprium = find_flow(ItemId::Cuprium);
    assert_close(cuprium.production_per_min, 600.0, "赤铜块稳态总产出");
    assert_close(
        cuprium.internal_consumption_per_min,
        600.0,
        "赤铜块稳态内部消耗",
    );
    assert_close(cuprium.self_return_per_min, 15.0, "赤铜块 2阶衡阵列自返料");

    let heavy_x = find_flow(ItemId::XiraniteHeavy);
    assert_close(heavy_x.production_per_min, 60.0, "重息壤总产出");
    assert_close(heavy_x.internal_consumption_per_min, 24.0, "重息壤内部消耗");
    assert_close(heavy_x.net_output_per_min, 36.0, "重息壤稳态净产");

    let scorched_part = find_flow(ItemId::CupriumScorchedPart);
    assert_close(scorched_part.production_per_min, 18.0, "灼铜零件总产出");
    assert_close(
        scorched_part.internal_consumption_per_min,
        6.0,
        "灼铜零件内部消耗",
    );
    assert_close(scorched_part.net_output_per_min, 12.0, "灼铜零件稳态净产");
}

/// 校验控产中间产物在盈余、缺口和独立目标三种情形下的行为。
#[test]
fn controlled_intermediate_production_handles_surplus_shortfall_and_standalone() {
    use aic_planner::ItemFlowRole;

    // 1. 控产中间产物覆盖下游消费：自动扣减内部消耗并输出净余，同时无需手动做减法。
    let mut req = PlanRequest::new(
        RegionId::Wuling,
        vec![
            PlanTarget {
                item: ItemId::BatteryWulingHc,
                rate_per_min: 6.0,
            },
            PlanTarget {
                item: ItemId::BatteryWulingSc,
                rate_per_min: 6.0,
            },
            PlanTarget {
                item: ItemId::CupriumBrightCube,
                rate_per_min: 60.0,
            },
            PlanTarget {
                item: ItemId::CupkgLuminariteComponent,
                rate_per_min: 30.0,
            },
            PlanTarget {
                item: ItemId::CupkgHeavyIc,
                rate_per_min: 30.0,
            },
            PlanTarget {
                item: ItemId::CupriumScorchedComponent,
                rate_per_min: 6.0,
            },
        ],
    );
    req.production_targets.insert(ItemId::XiraniteHeavy, 60.0);
    req.production_targets
        .insert(ItemId::CupriumScorchedPart, 18.0);
    req.recipe_overrides.insert(
        ItemId::CupriumBright,
        vec![RecipeId::BrightCupriumFromGas.into()],
    );

    let res = plan(&req).expect("控产中间产物规划应成功收敛");
    assert!(
        res.resources.iter().all(|r| !r.exceeded),
        "控产中间产物不应超出地区资源上限：{:?}",
        res.resources
            .iter()
            .filter(|r| r.exceeded)
            .collect::<Vec<_>>()
    );

    let heavy = res
        .items
        .iter()
        .find(|f| f.item == ItemId::XiraniteHeavy)
        .unwrap();
    assert_eq!(heavy.role, ItemFlowRole::Controlled);
    assert_close(heavy.production_per_min, 60.0, "重息壤控产总产出");
    assert_close(heavy.internal_consumption_per_min, 24.0, "重息壤内部消耗");
    assert_close(heavy.net_output_per_min, 36.0, "重息壤控产净余");

    let part = res
        .items
        .iter()
        .find(|f| f.item == ItemId::CupriumScorchedPart)
        .unwrap();
    assert_eq!(part.role, ItemFlowRole::Controlled);
    assert_close(part.production_per_min, 18.0, "灼铜零件控产总产出");
    assert_close(part.internal_consumption_per_min, 6.0, "灼铜零件内部消耗");
    assert_close(part.net_output_per_min, 12.0, "灼铜零件控产净余");

    // 2. 控产中间产物低于下游需求：上游严格锁定在设定产速并产生清晰缺口告警。
    req.production_targets.insert(ItemId::Xiranite, 480.0);
    let capped = plan(&req).expect("控产锁定低于下游需求时应给出缺口诊断");
    let xir = capped
        .items
        .iter()
        .find(|f| f.item == ItemId::Xiranite)
        .unwrap();
    assert_eq!(xir.role, ItemFlowRole::Controlled);
    assert_close(xir.production_per_min, 480.0, "息壤锁定总产出");
    assert_close(xir.internal_consumption_per_min, 489.0, "息壤下游需求");
    assert_close(xir.net_output_per_min, -9.0, "息壤控产净缺口");
    assert!(
        capped
            .warnings
            .iter()
            .any(|w| w.message.contains("控产物品「息壤」") && w.message.contains("9.00/min")),
        "应输出控产缺口告警"
    );
    assert!(
        capped
            .recipes
            .iter()
            .all(|r| r.recipe != RecipeId::XiraniteFromXiragen),
        "息壤锁定 480/min 后不应再展开固气转化机"
    );

    // 3. 仅指定控产中间产物、不设最终净目标也应合法求解。
    let mut standalone = PlanRequest::new(RegionId::Wuling, Vec::new());
    standalone
        .production_targets
        .insert(ItemId::XiraniteHeavy, 60.0);
    let standalone_res = plan(&standalone).expect("仅指定控产中间产物应可独立规划");
    let h = standalone_res
        .items
        .iter()
        .find(|f| f.item == ItemId::XiraniteHeavy)
        .unwrap();
    assert_close(h.production_per_min, 60.0, "独立控产总产出");
    assert_close(h.net_output_per_min, 60.0, "独立控产净产出");
}

/// 校验共享中间产物在合成树中提取，机器总量与全局 BOM 一致。
#[test]
fn shared_subtrees_are_extracted_and_tree_machines_match_global_bom() {
    use std::collections::BTreeMap;

    fn sum_tree_recipes(nodes: &[aic_planner::TreeNode], out: &mut BTreeMap<RecipeId, f64>) {
        for n in nodes {
            if !n.combined_recipes.is_empty() {
                for part in &n.combined_recipes {
                    *out.entry(part.recipe).or_insert(0.0) += part.workload.exact();
                }
            } else if let (Some(rid), Some(workload)) = (n.recipe, &n.workload) {
                *out.entry(rid).or_insert(0.0) += workload.exact();
            }
            sum_tree_recipes(&n.children, out);
        }
    }

    fn find_node(nodes: &[aic_planner::TreeNode], item: ItemId) -> Option<&aic_planner::TreeNode> {
        for n in nodes {
            if n.item == Some(item) && !n.combined_recipes.is_empty() {
                return Some(n);
            }
            if let Some(found) = find_node(&n.children, item) {
                return Some(found);
            }
        }
        None
    }

    let mut req = PlanRequest::new(
        RegionId::Wuling,
        vec![
            PlanTarget {
                item: ItemId::BatteryWulingHc,
                rate_per_min: 6.0,
            },
            PlanTarget {
                item: ItemId::BatteryWulingSc,
                rate_per_min: 6.0,
            },
            PlanTarget {
                item: ItemId::CupriumBrightCube,
                rate_per_min: 60.0,
            },
            PlanTarget {
                item: ItemId::CupkgLuminariteComponent,
                rate_per_min: 30.0,
            },
            PlanTarget {
                item: ItemId::CupkgHeavyIc,
                rate_per_min: 30.0,
            },
            PlanTarget {
                item: ItemId::CupriumScorchedComponent,
                rate_per_min: 6.0,
            },
        ],
    );
    req.production_targets.insert(ItemId::XiraniteHeavy, 60.0);
    req.production_targets
        .insert(ItemId::CupriumScorchedPart, 18.0);

    let res = plan(&req).expect("武陵共享抽树规划应成功（无需覆写辉铜配方）");
    assert!(
        res.recipes
            .iter()
            .any(|r| r.recipe == RecipeId::BrightCupriumFromGas),
        "辉铜默认应优先走固气转化机路线"
    );

    // 植物自循环与主产+副产提纯闭环均应折叠为单一组合节点。
    let sandleaf =
        find_node(&res.tree_roots, ItemId::Sandleaf).expect("砂叶应折叠为自循环组合节点");
    assert_eq!(sandleaf.combined_recipes.len(), 2);
    assert!(
        sandleaf.children.is_empty(),
        "旱地作物自循环不应再嵌套种子子节点"
    );

    let jincao = find_node(&res.tree_roots, ItemId::Jincao).expect("锦草应折叠为自循环组合节点");
    assert_eq!(jincao.combined_recipes.len(), 2);
    assert_eq!(jincao.children.len(), 1, "水培作物自循环仅保留清水外部输入");

    let clear_gas = find_node(&res.tree_roots, ItemId::CupriumBrightGasClear)
        .expect("清型辉铜气应折叠为气反+提纯组合节点");
    assert_eq!(clear_gas.combined_recipes.len(), 2);

    let xircon_eff = find_node(&res.tree_roots, ItemId::XirconEffluent)
        .expect("壤晶废液应折叠为反应池+提纯组合节点");
    assert_eq!(xircon_eff.combined_recipes.len(), 2);

    // 关键共享中间产物均应作为独立根节点统一收束在 tree_roots 中，且以全量稳态速率展开。
    let find_root = |item: ItemId| {
        res.tree_roots
            .iter()
            .find(|n| n.item == Some(item))
            .unwrap_or_else(|| panic!("tree_roots 缺少共享独立树 {:?}", item))
    };
    assert_close(
        find_root(ItemId::XiraniteHeavy).rate_per_min.unwrap(),
        60.0,
        "独立树重息壤速率",
    );
    assert_close(
        find_root(ItemId::CupriumScorchedPart).rate_per_min.unwrap(),
        18.0,
        "独立树灼铜零件速率",
    );
    assert_close(
        find_root(ItemId::Xiranite).rate_per_min.unwrap(),
        489.0,
        "独立树息壤速率",
    );
    assert_close(
        find_root(ItemId::Cuprium).rate_per_min.unwrap(),
        600.0,
        "独立树赤铜块速率",
    );
    assert_close(
        find_root(ItemId::OriginiumPowderDense)
            .rate_per_min
            .unwrap(),
        300.0,
        "独立树致密源石粉末速率",
    );

    // 统一多树的全部配方台数之和，必须与全局配方汇总完全一致（零重复、零漏算）。
    let mut tree_machines = BTreeMap::new();
    sum_tree_recipes(&res.tree_roots, &mut tree_machines);

    assert_eq!(
        tree_machines.len(),
        res.recipes.len(),
        "树视图活跃配方数应与全局配方数一致"
    );
    for rs in &res.recipes {
        let got = *tree_machines.get(&rs.recipe).unwrap_or(&0.0);
        assert_close(got, rs.workload.exact(), rs.recipe_name.as_str());
    }
}

/// 校验自定义组合配方折叠为单节点后稳态与原子规划一致。
#[test]
fn custom_composite_recipe_matches_atomic_bom_and_steady_state_items() {
    // 对照组：纯原子配方计算 90/min 灼铜块。
    let base_req = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::CupriumScorched,
            rate_per_min: 90.0,
        }],
    );
    let base_res = plan(&base_req).expect("基线灼铜块规划应成功");

    // 实验组：把「赫铜平衡炉 + 固气赫铜 + 气反灼铜 + 固气灼铜」打包为一个自定义组合配方。
    let mut comp_req = base_req.clone();
    comp_req.custom_composites.push(CustomCompositeRecipe {
        id: "scorched_block_line".to_string(),
        name: "灼铜块气相产线".to_string(),
        members: vec![
            (RecipeId::BalanceRedCuprium, 1.0),
            (RecipeId::GasRedCupriumFromSolid, 1.0),
            (RecipeId::ReactGasScorchedCuprium, 1.0),
            (RecipeId::ScorchedCupriumFromGas, 1.0),
        ],
    });
    comp_req.recipe_overrides.insert(
        ItemId::CupriumScorched,
        vec![ProcessId::Composite("scorched_block_line".to_string())],
    );

    let comp_res = plan(&comp_req).expect("自定义组合配方规划应成功");

    // 1. 树中灼铜块应为单个组合节点，包含 4 条成员配方，内部赫铜块/气态赫铜/气态灼铜已抵消。
    let root = &comp_res.tree_roots[0];
    assert_eq!(root.item, Some(ItemId::CupriumScorched));
    assert_eq!(root.recipe_name.as_deref(), Some("灼铜块气相产线"));
    assert_eq!(root.combined_recipes.len(), 4);
    assert!(
        !root.children.iter().any(|c| matches!(
            c.item,
            Some(ItemId::CupriumRed | ItemId::CupriumRedGas | ItemId::CupriumScorchedGas)
        )),
        "组合配方内部抵消的中间产物不应再暴露在组合节点下"
    );

    // 2. 游戏内检测指标（底层物品稳态速率、BOM、源头资源、耗电）必须与基线完全一致。
    assert_eq!(comp_res.bom, base_res.bom, "组合配方不得改变真实设备 BOM");
    assert_eq!(comp_res.power, base_res.power, "组合配方不得改变电网功耗");
    assert_eq!(
        comp_res.items.len(),
        base_res.items.len(),
        "物品稳态速率表反映游戏内检测，应完整保留内部中间产物"
    );
    for (a, b) in comp_res.items.iter().zip(base_res.items.iter()) {
        assert_eq!(a.item, b.item);
        assert_close(a.production_per_min, b.production_per_min, &a.item_name);
        assert_close(
            a.internal_consumption_per_min,
            b.internal_consumption_per_min,
            &a.item_name,
        );
    }
}

/// 校验极小目标速率被拒，禁用环境维持后依赖配方被剪枝。
#[test]
fn rejects_tiny_target_rates_and_respects_disabled_environment_maintenance() {
    // 1. 极小正目标速率不应被静默吞成空报告，应明确返回 InvalidTargetRate。
    let tiny = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::Xiranite,
            rate_per_min: 1e-9,
        }],
    );
    assert!(
        matches!(plan(&tiny), Err(PlanError::InvalidTargetRate { .. })),
        "低于最小有效速率的目标应报错"
    );

    // 2. 禁用环境维持配方时，依赖该环境的生产配方也应被剪枝而不是绕过禁用规则。
    let maint_ids: Vec<RecipeId> = aic_data::CATALOG
        .recipes()
        .filter(|r| r.kind.is_environment_maintenance() || r.kind.is_formation_maintenance())
        .map(|r| r.id)
        .collect();
    assert!(!maint_ids.is_empty(), "应存在环境维持配方");

    let mut req = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::Equiranite,
            rate_per_min: 30.0,
        }],
    );
    for rid in maint_ids {
        req.disabled_recipes.insert(ProcessId::Atomic(rid));
    }
    let result = plan(&req);
    assert!(
        matches!(result, Err(PlanError::NoAvailableRecipe { .. })),
        "禁用全部环境维持配方后，依赖环境域的目标不应绕过禁用规则：{result:?}"
    );
}

/// 校验环境发射机触达地区上限时规划器明确告警。
#[test]
fn reports_warning_when_environment_emitter_exceeds_region_limit() {
    // 通过建筑上限覆写限制气体散布机最多 1 台，需求 300/min 气态灼铜（需 10 台气体反应炉 → 3 台散布机），
    // 验证规划器显式发出 Warn 缺口告警而非静默截断。
    let mut req = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::CupriumScorchedGas,
            rate_per_min: 300.0,
        }],
    );
    req.external_inputs.insert(ItemId::Acridgen);
    req.building_limit_overrides
        .insert(BuildingId::GasDispersingUnit, Some(1));
    let res = plan(&req).expect("高目标产速规划应返回带告警的结果");
    assert!(
        res.warnings.iter().any(|w| {
            w.level == aic_planner::WarningLevel::Warn
                && w.message.contains("环境设备")
                && w.message.contains("缺口")
        }),
        "环境发射设备受地区上限截断时必须输出 Warn 级别缺口告警，实际告警：{:?}",
        res.warnings
    );
}

/// 校验明晦衡投影来源按相位分别计入规划需求。
#[test]
fn projection_emitters_are_counted_per_phase() {
    // 1 个满带明区与 1 个满带晦区各需 4 台阵列设备；不能按“分影炉 2 片容量”合并成 4 台。
    let mut req = PlanRequest::new(
        RegionId::Wuling,
        vec![
            PlanTarget {
                item: ItemId::Luminarite,
                rate_per_min: 150.0,
            },
            PlanTarget {
                item: ItemId::Turbidarite,
                rate_per_min: 150.0,
            },
        ],
    );
    req.external_inputs.insert(ItemId::Xiranite);
    let res = plan(&req).expect("明、晦各一区规划应当成功");

    let light: Vec<_> = res
        .formation_allocations
        .iter()
        .filter(|allocation| allocation.label == "明阵")
        .collect();
    let dark: Vec<_> = res
        .formation_allocations
        .iter()
        .filter(|allocation| allocation.label == "晦阵")
        .collect();
    assert_eq!(light.len(), 1, "明阵列应独立形成一条分配记录");
    assert_eq!(dark.len(), 1, "晦阵列应独立形成一条分配记录");
    assert_eq!(light[0].emitter_count, 4, "4 阶明区应计 4 台单阵列设备");
    assert_eq!(dark[0].emitter_count, 4, "4 阶晦区应计 4 台单阵列设备");
    assert_eq!(
        light[0].emitter_count + dark[0].emitter_count,
        8,
        "明、晦不能共享分区容量：合计应为 8 台"
    );
}

/// 校验衡投影区必须由成对的两侧来源供给。
#[test]
fn equilibrium_projection_zone_needs_both_sides() {
    let mut req = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::Equiranite,
            rate_per_min: 30.0,
        }],
    );
    req.external_inputs.insert(ItemId::Xiranite);
    let res = plan(&req).expect("1 个 2 阶衡区规划应当成功");

    let equilibrium: Vec<_> = res
        .formation_allocations
        .iter()
        .filter(|allocation| allocation.label == "衡阵")
        .collect();
    assert_eq!(equilibrium.len(), 1, "衡阵列应独立形成一条分配记录");
    assert_eq!(
        equilibrium[0].emitter_count, 4,
        "1 个 2 阶衡区需要 2 明 + 2 晦，单台分影炉无法独自提供同一区的两侧"
    );
}

/// 校验配方图节点显示实际启用的回退环境发射机。
#[test]
fn environment_graph_node_uses_actual_fallback_emitter() {
    let mut req = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::Luminarite,
            rate_per_min: 150.0,
        }],
    );
    req.external_inputs.insert(ItemId::Xiranite);
    req.building_limit_overrides
        .insert(BuildingId::ForgeOfLuminanceBipolar, Some(0));
    let res = plan(&req).expect("禁用分影明晦炉后应回退到单侧明晦炉");

    let allocation = res
        .formation_allocations
        .iter()
        .find(|allocation| allocation.maintenance_recipe == RecipeId::RunForgeOfLuminance)
        .expect("应存在阵列维持设备分配");
    assert_eq!(allocation.emitter, BuildingId::ForgeOfLuminance);
    let node = res
        .graph
        .nodes
        .iter()
        .find(|node| node.recipe == Some(RecipeId::RunForgeOfLuminance))
        .expect("依赖图应包含环境维持节点");
    assert_eq!(
        node.building,
        Some(BuildingId::ForgeOfLuminance),
        "依赖图节点应使用实际回退后的发射设备"
    );
}

/// 校验副产物同时作为最终目标与回收输入时共用同一余额账本，不得重复消耗破坏物料守恒。
#[test]
fn byproduct_target_and_recycler_share_single_ledger_conservation() {
    let mut req = PlanRequest::new(
        RegionId::Wuling,
        vec![
            PlanTarget {
                item: ItemId::CupriumBrightGasClear,
                rate_per_min: 60.0,
            },
            PlanTarget {
                item: ItemId::CupriumBrightGasTurbid,
                rate_per_min: 30.0,
            },
        ],
    );
    // 走原子回收+主产优先级链，验证“浊型辉铜气”不会同时被目标抵扣和提纯机回收重复消耗。
    req.recipe_overrides.insert(
        ItemId::CupriumBrightGasClear,
        vec![
            ProcessId::Atomic(RecipeId::PurifyClearBrightCupriumGas),
            ProcessId::Atomic(RecipeId::ReactBrightCupriumGas),
        ],
    );
    let res = plan(&req).expect("清/浊辉铜气联合目标规划应当成功");

    let turbid = res
        .items
        .iter()
        .find(|f| f.item == ItemId::CupriumBrightGasTurbid)
        .expect("稳态表应包含浊型辉铜气");
    let clear = res
        .items
        .iter()
        .find(|f| f.item == ItemId::CupriumBrightGasClear)
        .expect("稳态表应包含清型辉铜气");
    assert_close(
        clear.production_per_min - clear.internal_consumption_per_min,
        60.0,
        "清型辉铜气净产出守恒",
    );
    assert_close(
        turbid.production_per_min - turbid.internal_consumption_per_min,
        30.0,
        "浊型辉铜气总产出减内部回收消耗必须恰好等于 30/min 目标，不得重复占用同一副产",
    );
    assert_close(
        turbid.net_output_per_min,
        30.0,
        "浊型辉铜气净产出必须等于 30/min 目标",
    );
    assert!(
        !res.warnings.iter().any(|w| w.message.contains("供给缺口")),
        "副产守恒求解后不应存在供给缺口告警：{:?}",
        res.warnings
    );
}

/// 校验多配方共享受限建筑（天有洪炉上限 16 台）时，按逐配方取整后的整数实际台数硬约束绝不超限。
#[test]
fn integer_building_cap_prevents_multi_recipe_rounding_overflow() {
    // 需求 465/min 息壤（需 15.5 → 实建 16 台天有洪炉）+ 30/min 重息壤（若用天有洪炉需 0.5 → 1 台，合计 17 > 16），
    // 按整数实际台数硬约束时，重息壤不能再抢占残余 0.5 台小数额度，必须回退到平衡炉。
    let mut req = PlanRequest::new(
        RegionId::Wuling,
        vec![
            PlanTarget {
                item: ItemId::Xiranite,
                rate_per_min: 465.0,
            },
            PlanTarget {
                item: ItemId::XiraniteHeavy,
                rate_per_min: 30.0,
            },
        ],
    );
    req.recipe_overrides.insert(
        ItemId::XiraniteHeavy,
        vec![
            ProcessId::Atomic(RecipeId::ForgeHeavyXiranite),
            ProcessId::Atomic(RecipeId::BalanceHeavyXiranite),
        ],
    );
    let res = plan(&req).expect("多配方共享天有洪炉上限时应成功回退");

    let forge_bom = res
        .bom
        .iter()
        .find(|entry| entry.building == BuildingId::ForgeOfTheSky)
        .expect("BOM 应包含天有洪炉");
    assert!(
        forge_bom.actual_count <= 16,
        "多配方共享天有洪炉的实际取整台数之和不得超过地区上限 16，实际 {}",
        forge_bom.actual_count
    );
    assert!(
        res.recipes
            .iter()
            .any(|r| r.recipe == RecipeId::BalanceHeavyXiranite),
        "天有洪炉整数台数耗尽后，重息壤应自动回退到平衡炉"
    );
}

/// 校验超大有限速率、NaN 与 Inf 均在入口被强类型拒绝，不会饱和到 u32::MAX 或在 BOM 汇总溢出。
#[test]
fn extreme_or_non_finite_target_rates_are_rejected_cleanly() {
    for bad_rate in [1e12, f64::MAX, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let req = PlanRequest::new(
            RegionId::Wuling,
            vec![PlanTarget {
                item: ItemId::Origocrust,
                rate_per_min: bad_rate,
            }],
        );
        assert!(
            matches!(plan(&req), Err(PlanError::InvalidTargetRate { .. })),
            "异常目标速率 {bad_rate:?} 应返回 InvalidTargetRate"
        );
    }

    // 超大自定义组合比例也必须在入口报错，不得穿透至整数台数溢出。
    let mut bad_comp = PlanRequest::new(
        RegionId::ValleyIv,
        vec![PlanTarget {
            item: ItemId::Origocrust,
            rate_per_min: 30.0,
        }],
    );
    bad_comp
        .custom_composites
        .push(aic_planner::CustomCompositeRecipe {
            id: "huge_ratio".to_string(),
            name: "超大比例测试".to_string(),
            members: vec![(RecipeId::ForgeHeavyXiranite, 1e12)],
        });
    assert!(
        matches!(
            plan(&bad_comp),
            Err(PlanError::InvalidCompositeRecipe { .. })
        ),
        "超大组合比例应返回 InvalidCompositeRecipe"
    );
}

/// 校验未知 `disabled_recipes` 在入口报错，且多建筑同时触顶及无后续候选截断均如实诊断。
#[test]
fn validates_unknown_disabled_recipes_and_reports_accurate_cap_truncation_outcomes() {
    // 1. 禁用列表包含未知组合配方 ID 时应报错，不得静默忽略。
    let mut bad_disabled = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::Origocrust,
            rate_per_min: 30.0,
        }],
    );
    bad_disabled
        .disabled_recipes
        .insert(ProcessId::Composite("typo_unknown_composite".to_string()));
    assert!(
        matches!(
            plan(&bad_disabled),
            Err(PlanError::UnknownCompositeRecipe { .. })
        ),
        "未知组合禁用配方应返回 UnknownCompositeRecipe"
    );

    // 2. 自定义组合配方同时触碰两种建筑上限，且无后续候选时应列出全部触顶建筑并明确报缺口（Warn）。
    let mut multi_cap = PlanRequest::new(
        RegionId::Wuling,
        vec![PlanTarget {
            item: ItemId::CupriumScorched,
            rate_per_min: 120.0,
        }],
    );
    multi_cap.external_inputs.insert(ItemId::Cuprium);
    multi_cap.external_inputs.insert(ItemId::Acridgen);
    let balance_bld = aic_data::CATALOG
        .recipe(RecipeId::BalanceRedCuprium)
        .default_building();
    let react_bld = aic_data::CATALOG
        .recipe(RecipeId::ReactGasScorchedCuprium)
        .default_building();
    assert_ne!(balance_bld, react_bld, "测试组合应横跨两种不同受限建筑");

    multi_cap
        .custom_composites
        .push(aic_planner::CustomCompositeRecipe {
            id: "dual_cap_line".to_string(),
            name: "双受限测试组合".to_string(),
            members: vec![
                (RecipeId::BalanceRedCuprium, 1.0),
                (RecipeId::GasRedCupriumFromSolid, 1.0),
                (RecipeId::ReactGasScorchedCuprium, 1.0),
                (RecipeId::ScorchedCupriumFromGas, 1.0),
            ],
        });
    multi_cap.recipe_overrides.insert(
        ItemId::CupriumScorched,
        vec![ProcessId::Composite("dual_cap_line".to_string())],
    );
    multi_cap
        .building_limit_overrides
        .insert(balance_bld, Some(1));
    multi_cap
        .building_limit_overrides
        .insert(react_bld, Some(1));

    let res = plan(&multi_cap).expect("触顶但无后续候选的规划应返回带缺口告警的结果");
    let trunc_warn = res
        .warnings
        .iter()
        .find(|w| w.message.contains("双受限测试组合") && w.message.contains("触碰地区上限"))
        .expect("应输出触顶诊断告警");
    assert_eq!(
        trunc_warn.level,
        aic_planner::WarningLevel::Warn,
        "无后续候选承接形成缺口时告警级别应为 Warn"
    );
    let b1_name = aic_data::CATALOG.building(balance_bld).name;
    let b2_name = aic_data::CATALOG.building(react_bld).name;
    assert!(
        trunc_warn.message.contains(b1_name) && trunc_warn.message.contains(b2_name),
        "多建筑同时触顶时诊断必须列出全部触顶建筑（{b1_name}、{b2_name}），实际：{}",
        trunc_warn.message
    );
    assert!(
        trunc_warn.message.contains("缺口") && !trunc_warn.message.contains("已自动回退"),
        "无后续候选时不得误报已自动回退，实际：{}",
        trunc_warn.message
    );
}
