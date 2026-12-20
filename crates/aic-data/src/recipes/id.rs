//! 配方强类型标识定义。

use crate::common::define_id_enum;

define_id_enum! {
    /// 配方强类型标识（按语义明确的英文 `snake_case` 命名）。
    pub enum RecipeId {
        // 源头采集
        ExtractOriginiumOre => "extract_originium_ore",
        ExtractAmethystOre => "extract_amethyst_ore",
        ExtractFerriumOre => "extract_ferrium_ore",
        ExtractCupriumOre => "extract_cuprium_ore",
        PumpCleanWater => "pump_clean_water",
        PumpPrecipitationAcid => "pump_precipitation_acid",
        DumpCleanWater => "dump_clean_water",
        DumpPrecipitationAcid => "dump_precipitation_acid",
        ExtractXiragen => "extract_xiragen",
        ExtractInergen => "extract_inergen",
        PurifySewageAtNode => "purify_sewage_at_node",

        // 种植与采种
        PlantSandleaf => "plant_sandleaf",
        PickSandleafSeed => "pick_sandleaf_seed",
        PlantBuckflower => "plant_buckflower",
        PickBuckflowerSeed => "pick_buckflower_seed",
        PlantCitrome => "plant_citrome",
        PickCitromeSeed => "pick_citrome_seed",
        PlantAketine => "plant_aketine",
        PickAketineSeed => "pick_aketine_seed",
        PlantJincao => "plant_jincao",
        PickJincaoSeed => "pick_jincao_seed",
        PlantYazhen => "plant_yazhen",
        PickYazhenSeed => "pick_yazhen_seed",

        // 粉碎机
        ShredOriginiumPowder => "shred_originium_powder",
        ShredOrigocrustPowder => "shred_origocrust_powder",
        ShredAmethystPowder => "shred_amethyst_powder",
        ShredFerriumPowder => "shred_ferrium_powder",
        ShredCarbonPowder => "shred_carbon_powder",
        ShredSandleafPowder => "shred_sandleaf_powder",
        ShredBuckflowerPowder => "shred_buckflower_powder",
        ShredCitromePowder => "shred_citrome_powder",
        ShredAketinePowder => "shred_aketine_powder",
        ShredJincaoPowder => "shred_jincao_powder",
        ShredYazhenPowder => "shred_yazhen_powder",
        ShredCupriumPowder => "shred_cuprium_powder",

        // 研磨机
        GrindDenseOriginiumPowder => "grind_dense_originium_powder",
        GrindDenseOrigocrustPowder => "grind_dense_origocrust_powder",
        GrindDenseCarbonPowder => "grind_dense_carbon_powder",
        GrindCrystonPowder => "grind_cryston_powder",
        GrindDenseFerriumPowder => "grind_dense_ferrium_powder",
        GrindGroundBuckflowerPowder => "grind_ground_buckflower_powder",
        GrindGroundCitromePowder => "grind_ground_citrome_powder",

        // 精炼炉
        RefineOrigocrustFromOre => "refine_origocrust_from_ore",
        RefineOrigocrustFromPowder => "refine_origocrust_from_powder",
        RefineOrigocrustPowder => "refine_origocrust_powder",
        RefineDenseOrigocrustPowder => "refine_dense_origocrust_powder",
        RefinePackedOrigocrust => "refine_packed_origocrust",
        RefineAmethystFiber => "refine_amethyst_fiber",
        RefineAmethystFiberFromPowder => "refine_amethyst_fiber_from_powder",
        RefineCrystonFiber => "refine_cryston_fiber",
        RefineFerrium => "refine_ferrium",
        RefineFerriumFromPowder => "refine_ferrium_from_powder",
        RefineSteel => "refine_steel",
        RefineCarbonFromSandleaf => "refine_carbon_from_sandleaf",
        RefineCarbonFromBuckflower => "refine_carbon_from_buckflower",
        RefineCarbonFromCitrome => "refine_carbon_from_citrome",
        RefineCarbonFromJincao => "refine_carbon_from_jincao",
        RefineCarbonFromYazhen => "refine_carbon_from_yazhen",
        RefineCarbonPowderFromBuckflower => "refine_carbon_powder_from_buckflower",
        RefineCarbonPowderFromCitrome => "refine_carbon_powder_from_citrome",
        RefineCarbonPowderFromSandleaf => "refine_carbon_powder_from_sandleaf",
        RefineCarbonPowderFromJincao => "refine_carbon_powder_from_jincao",
        RefineCarbonPowderFromYazhen => "refine_carbon_powder_from_yazhen",
        RefineDenseCarbonFromBuckflower => "refine_dense_carbon_from_buckflower",
        RefineDenseCarbonFromCitrome => "refine_dense_carbon_from_citrome",
        RefineStabilizedCarbon => "refine_stabilized_carbon",
        RefineCuprium => "refine_cuprium",

        // 配件机
        FitAmethystPart => "fit_amethyst_part",
        FitCrystonPart => "fit_cryston_part",
        FitFerriumPart => "fit_ferrium_part",
        FitSteelPart => "fit_steel_part",
        FitCupriumPart => "fit_cuprium_part",
        FitRedCupriumPart => "fit_red_cuprium_part",
        FitScorchedCupriumPart => "fit_scorched_cuprium_part",
        FitLuminCupriumPart => "fit_lumin_cuprium_part",
        FitTurbidCupriumPart => "fit_turbid_cuprium_part",
        FitBrightCupriumPart => "fit_bright_cuprium_part",

        // 塑形机
        MouldAmethystBottle => "mould_amethyst_bottle",
        MouldCrystonBottle => "mould_cryston_bottle",
        MouldFerriumBottle => "mould_ferrium_bottle",
        MouldSteelBottle => "mould_steel_bottle",
        MouldCupriumBottle => "mould_cuprium_bottle",
        MouldRedCupriumBottle => "mould_red_cuprium_bottle",
        MouldCupriumJar => "mould_cuprium_jar",

        // 灌装机（仅保留成品胶囊/罐头与封装必需溶液瓶，跳过不常用的杂项瓶子×液体灌装）
        FillBuckCapsule => "fill_buck_capsule",
        FillBuckCapsuleB => "fill_buck_capsule_b",
        FillBuckCapsuleA => "fill_buck_capsule_a",
        FillCannedCitrome => "fill_canned_citrome",
        FillCannedCitromeB => "fill_canned_citrome_b",
        FillCannedCitromeA => "fill_canned_citrome_a",
        FillFerriumBottleJincao => "fill_ferrium_bottle_jincao",
        FillFerriumBottleYazhen => "fill_ferrium_bottle_yazhen",
        FillCupriumBottleJincao => "fill_cuprium_bottle_jincao",
        FillCupriumBottleYazhen => "fill_cuprium_bottle_yazhen",

        // 拆解机（只拆解本仓保留的 4 种溶液瓶）
        DismantleFerriumBottleJincao => "dismantle_ferrium_bottle_jincao",
        DismantleFerriumBottleYazhen => "dismantle_ferrium_bottle_yazhen",
        DismantleCupriumBottleJincao => "dismantle_cuprium_bottle_jincao",
        DismantleCupriumBottleYazhen => "dismantle_cuprium_bottle_yazhen",

        // 封装机
        PackageLcValleyBattery => "package_lc_valley_battery",
        PackageScValleyBattery => "package_sc_valley_battery",
        PackageHcValleyBattery => "package_hc_valley_battery",
        PackageIndustrialExplosive => "package_industrial_explosive",
        PackageLcWulingBattery => "package_lc_wuling_battery",
        PackageJincaoDrink => "package_jincao_drink",
        PackageYazhenSyringe => "package_yazhen_syringe",
        PackageScWulingBattery => "package_sc_wuling_battery",
        PackageJincaoTea => "package_jincao_tea",
        PackageYazhenSyringeA => "package_yazhen_syringe_a",
        PackageFilterCore => "package_filter_core",
        PackageHcWulingBattery => "package_hc_wuling_battery",
        PackageCupkgLuminariteComponent => "package_cupkg_luminarite_component",
        PackageCupkgHeavyIc => "package_cupkg_heavy_ic",
        PackageBrightCupriumCube => "package_bright_cuprium_cube",

        // 装备原件机
        AssembleAmethystComponent => "assemble_amethyst_component",
        AssembleFerriumComponent => "assemble_ferrium_component",
        AssembleCrystonComponent => "assemble_cryston_component",
        AssembleXiraniteComponent => "assemble_xiranite_component",
        AssembleCupriumComponent => "assemble_cuprium_component",
        AssembleRedCupriumComponent => "assemble_red_cuprium_component",
        AssembleScorchedCupriumComponent => "assemble_scorched_cuprium_component",

        // 天有洪炉
        XiraniteFromStabilizedCarbon => "xiranite_from_stabilized_carbon",
        ForgeHeavyXiranite => "forge_heavy_xiranite",
        XiraniteFromCarbon => "xiranite_from_carbon",

        // 反应池 / 扩容反应池
        MixLiquidXiranite => "mix_liquid_xiranite",
        MixJincaoSolution => "mix_jincao_solution",
        MixYazhenSolution => "mix_yazhen_solution",
        MixXirconEffluent => "mix_xircon_effluent",
        MixXircon => "mix_xircon",
        MixLiquidHeavyXiranite => "mix_liquid_heavy_xiranite",
        MixCupriumSolution => "mix_cuprium_solution",
        MixRedCuprium => "mix_red_cuprium",

        // 提纯机
        PurifyXirconEffluent => "purify_xircon_effluent",
        PurifyRedCupriumSolution => "purify_red_cuprium_solution",
        PurifyGasRedCuprium => "purify_gas_red_cuprium",
        PurifyGasRedCupriumInert => "purify_gas_red_cuprium_inert",
        PurifyHeavyXiragen => "purify_heavy_xiragen",
        PurifyHeavyXiragenInert => "purify_heavy_xiragen_inert",
        PurifyClearBrightCupriumGas => "purify_clear_bright_cuprium_gas",

        // 气体反应炉
        ReactGasScorchedCuprium => "react_gas_scorched_cuprium",
        ReactBrightCupriumGas => "react_bright_cuprium_gas",

        // 液气转化机
        TransmuteWaterFromSteam => "transmute_water_from_steam",
        TransmuteSteamFromWater => "transmute_steam_from_water",
        TransmuteAcidFromAcridgen => "transmute_acid_from_acridgen",
        TransmuteAcridgenFromAcid => "transmute_acridgen_from_acid",
        TransmuteLiquidXiraniteFromXiragen => "transmute_liquid_xiranite_from_xiragen",
        TransmuteXiragenFromLiquidXiranite => "transmute_xiragen_from_liquid_xiranite",
        TransmuteLiquidHeavyXiraniteFromGas => "transmute_liquid_heavy_xiranite_from_gas",
        TransmuteHeavyXiragenFromLiquid => "transmute_heavy_xiragen_from_liquid",
        TransmuteCupriumSolutionFromGas => "transmute_cuprium_solution_from_gas",
        TransmuteGasCupriumFromSolution => "transmute_gas_cuprium_from_solution",
        TransmuteRedCupriumSolutionFromGas => "transmute_red_cuprium_solution_from_gas",
        TransmuteGasRedCupriumFromSolution => "transmute_gas_red_cuprium_from_solution",

        // 固气转化机
        XiraniteFromXiragen => "xiranite_from_xiragen",
        XiragenFromXiranite => "xiragen_from_xiranite",
        HeavyXiraniteFromGas => "heavy_xiranite_from_gas",
        HeavyXiragenFromSolid => "heavy_xiragen_from_solid",
        CupriumFromGas => "cuprium_from_gas",
        GasCupriumFromSolid => "gas_cuprium_from_solid",
        RedCupriumFromGas => "red_cuprium_from_gas",
        GasRedCupriumFromSolid => "gas_red_cuprium_from_solid",
        ScorchedCupriumFromGas => "scorched_cuprium_from_gas",
        GasScorchedCupriumFromSolid => "gas_scorched_cuprium_from_solid",
        EquiraniteFromGas => "equiranite_from_gas",
        GasEquiraniteFromSolid => "gas_equiranite_from_solid",
        EqupriumFromGas => "equprium_from_gas",
        GasEqupriumFromSolid => "gas_equprium_from_solid",
        BrightCupriumFromGas => "bright_cuprium_from_gas",
        ClearBrightCupriumGasFromSolid => "clear_bright_cuprium_gas_from_solid",

        // 平衡炉
        BalanceRedCuprium => "balance_red_cuprium",
        BalanceHeavyXiranite => "balance_heavy_xiranite",
        BalanceBrightCuprium => "balance_bright_cuprium",

        // 明晦阵列
        FormLuminariteT1 => "form_luminarite_t1",
        FormLuminariteT2 => "form_luminarite_t2",
        FormLuminariteT3 => "form_luminarite_t3",
        FormLuminariteT4 => "form_luminarite_t4",
        FormTurbidariteT1 => "form_turbidarite_t1",
        FormTurbidariteT2 => "form_turbidarite_t2",
        FormTurbidariteT3 => "form_turbidarite_t3",
        FormTurbidariteT4 => "form_turbidarite_t4",
        FormEquiraniteT1 => "form_equiranite_t1",
        FormEquiraniteT2 => "form_equiranite_t2",
        FormCupriumLuminT1 => "form_cuprium_lumin_t1",
        FormCupriumLuminT2 => "form_cuprium_lumin_t2",
        FormCupriumLuminT3 => "form_cuprium_lumin_t3",
        FormCupriumLuminT4 => "form_cuprium_lumin_t4",
        FormCupriumTurbidT1 => "form_cuprium_turbid_t1",
        FormCupriumTurbidT2 => "form_cuprium_turbid_t2",
        FormCupriumTurbidT3 => "form_cuprium_turbid_t3",
        FormCupriumTurbidT4 => "form_cuprium_turbid_t4",
        FormEqupriumT1 => "form_equprium_t1",
        FormEqupriumT2 => "form_equprium_t2",

        // 热能池发电
        BurnOriginiumOre => "burn_originium_ore",
        BurnLcValleyBattery => "burn_lc_valley_battery",
        BurnScValleyBattery => "burn_sc_valley_battery",
        BurnHcValleyBattery => "burn_hc_valley_battery",
        BurnLcWulingBattery => "burn_lc_wuling_battery",
        BurnScWulingBattery => "burn_sc_wuling_battery",
        BurnHcWulingBattery => "burn_hc_wuling_battery",

        // 废料处理
        TreatSewage => "treat_sewage",
        TreatXirconEffluent => "treat_xircon_effluent",
        TreatInertXirconEffluent => "treat_inert_xircon_effluent",
        TreatTurbidBrightCupriumGas => "treat_turbid_bright_cuprium_gas",

        // 环境维持运行
        DisperseInergen => "disperse_inergen",
        DisperseAcridgen => "disperse_acridgen",
        DisperseSteam => "disperse_steam",
        DisperseXiragen => "disperse_xiragen",
        RunForgeOfLuminance => "run_forge_of_luminance",

        // 重建供应端口交付
        DeliverCupkgLuminariteComponent => "deliver_cupkg_luminarite_component",
        DeliverCupkgHeavyIc => "deliver_cupkg_heavy_ic",
        DeliverCupriumBrightCube => "deliver_cuprium_bright_cube",
    }
}
