//! 配方强类型标识定义。

use crate::common::define_id_enum;

define_id_enum! {
    /// 配方强类型标识（按语义明确的英文 `snake_case` 命名）。
    pub enum RecipeId {
        // 源头采集
        ExtractOriginiumOre => "extract_originium_ore",
        ExtractFerriumOre => "extract_ferrium_ore",
        ExtractCupriumOre => "extract_cuprium_ore",
        PumpCleanWater => "pump_clean_water",
        PumpPrecipitationAcid => "pump_precipitation_acid",
        ExtractXiragen => "extract_xiragen",
        ExtractInergen => "extract_inergen",

        // 农作与基础加工
        PlantSandleaf => "plant_sandleaf",
        PickSandleafSeed => "pick_sandleaf_seed",
        ShredSandleafPowder => "shred_sandleaf_powder",
        PlantJincao => "plant_jincao",
        PickJincaoSeed => "pick_jincao_seed",

        ShredOriginiumPowder => "shred_originium_powder",
        GrindDenseOriginiumPowder => "grind_dense_originium_powder",
        RefineFerrium => "refine_ferrium",
        ShredFerriumPowder => "shred_ferrium_powder",
        RefineCuprium => "refine_cuprium",
        ShredCupriumPowder => "shred_cuprium_powder",

        RefineCarbonFromJincao => "refine_carbon_from_jincao",
        RefineCarbonFromSandleaf => "refine_carbon_from_sandleaf",
        ShredCarbonPowder => "shred_carbon_powder",
        GrindDenseCarbonPowder => "grind_dense_carbon_powder",
        RefineStabilizedCarbon => "refine_stabilized_carbon",

        // 武陵息壤与反应链
        XiraniteFromCarbon => "xiranite_from_carbon",
        XiraniteFromStabilizedCarbon => "xiranite_from_stabilized_carbon",
        XiraniteFromXiragen => "xiranite_from_xiragen",
        MixLiquidXiranite => "mix_liquid_xiranite",
        MixLiquidHeavyXiranite => "mix_liquid_heavy_xiranite",
        MixXirconEffluent => "mix_xircon_effluent",
        PurifyXirconEffluent => "purify_xircon_effluent",
        MixXircon => "mix_xircon",
        ForgeHeavyXiranite => "forge_heavy_xiranite",
        BalanceHeavyXiranite => "balance_heavy_xiranite",

        // 明晦阵列与零件加工
        FormLuminariteT4 => "form_luminarite_t4",
        FormTurbidariteT4 => "form_turbidarite_t4",
        FormEquiraniteT2 => "form_equiranite_t2",
        FormLuminCuprium => "form_lumin_cuprium",
        FormTurbidCuprium => "form_turbid_cuprium",
        FormEqupriumT2 => "form_equprium_t2",
        FitLuminCupriumPart => "fit_lumin_cuprium_part",
        FitTurbidCupriumPart => "fit_turbid_cuprium_part",

        // 成品封装与电池
        PackageCupkgLuminariteComponent => "package_cupkg_luminarite_component",
        PackageCupkgHeavyIc => "package_cupkg_heavy_ic",
        PackageLcWulingBattery => "package_lc_wuling_battery",
        PackageScWulingBattery => "package_sc_wuling_battery",
        PackageHcWulingBattery => "package_hc_wuling_battery",

        // 发电与废料处理
        BurnLcWulingBattery => "burn_lc_wuling_battery",
        BurnScWulingBattery => "burn_sc_wuling_battery",
        BurnHcWulingBattery => "burn_hc_wuling_battery",
        TreatInertXirconEffluent => "treat_inert_xircon_effluent",

        // 环境维持运行
        DisperseInergen => "disperse_inergen",
        DisperseAcridgen => "disperse_acridgen",
        RunBipolarForge => "run_bipolar_forge",
    }
}
