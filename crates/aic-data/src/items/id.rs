//! 物品强类型标识定义（按四号谷地低→高、再武陵 v1.0 → v1.7 任务节点引入顺序排列）。

use crate::common::define_id_enum;

define_id_enum! {
    /// 物品强类型标识（采用游戏官方英文 `snake_case`）。
    pub enum ItemId {
        // ==================== 自然资源：四号谷地（低→高） ====================
        OriginiumOre => "originium_ore",
        AmethystOre => "amethyst_ore",
        FerriumOre => "ferrium_ore",
        Buckflower => "buckflower",
        Citrome => "citrome",
        Aketine => "aketine",
        Sandleaf => "sandleaf",

        // ==================== 自然资源：武陵（v1.0 → v1.4） ====================
        CleanWater => "clean_water",
        Jincao => "jincao",
        Yazhen => "yazhen",
        CupriumOre => "cuprium_ore",
        PrecipitationAcid => "precipitation_acid",
        Xiragen => "xiragen",
        Inergen => "inergen",

        // ==================== 工业产物：四号谷地初级（源矿 / 紫晶 / 早期农作） ====================
        OriginiumPowder => "originium_powder",
        Origocrust => "origocrust",
        OrigocrustPowder => "origocrust_powder",
        AmethystFiber => "amethyst_fiber",
        AmethystPowder => "amethyst_powder",
        AmethystBottle => "amethyst_bottle",
        AmethystPart => "amethyst_part",
        AmethystComponent => "amethyst_component",
        BuckflowerSeed => "buckflower_seed",
        BuckflowerPowder => "buckflower_powder",
        CitromeSeed => "citrome_seed",
        CitromePowder => "citrome_powder",
        AketineSeed => "aketine_seed",
        AketinePowder => "aketine_powder",
        Carbon => "carbon",
        CarbonPowder => "carbon_powder",

        // ==================== 工业产物：四号谷地中级（蓝铁） ====================
        Ferrium => "ferrium",
        FerriumPowder => "ferrium_powder",
        FerriumBottle => "ferrium_bottle",
        FerriumPart => "ferrium_part",
        FerriumComponent => "ferrium_component",

        // ==================== 工业产物：四号谷地高级（砂叶研磨 / 密制晶体 / 高晶 / 钢 / 稳定碳） ====================
        SandleafSeed => "sandleaf_seed",
        SandleafPowder => "sandleaf_powder",
        GroundBuckflowerPowder => "ground_buckflower_powder",
        GroundCitromePowder => "ground_citrome_powder",
        DenseOriginiumPowder => "dense_originium_powder",
        DenseOrigocrustPowder => "dense_origocrust_powder",
        PackedOrigocrust => "packed_origocrust",
        CrystonPowder => "cryston_powder",
        CrystonFiber => "cryston_fiber",
        CrystonBottle => "cryston_bottle",
        CrystonPart => "cryston_part",
        CrystonComponent => "cryston_component",
        DenseFerriumPowder => "dense_ferrium_powder",
        Steel => "steel",
        SteelPart => "steel_part",
        SteelBottle => "steel_bottle",
        DenseCarbonPowder => "dense_carbon_powder",
        StabilizedCarbon => "stabilized_carbon",

        // ==================== 工业产物：武陵 v1.0（水培锦草/芽针 / 基础息壤） ====================
        JincaoSeed => "jincao_seed",
        JincaoPowder => "jincao_powder",
        JincaoSolution => "jincao_solution",
        FerriumBottleJincao => "ferrium_bottle_jincao",
        YazhenSeed => "yazhen_seed",
        YazhenPowder => "yazhen_powder",
        YazhenSolution => "yazhen_solution",
        FerriumBottleYazhen => "ferrium_bottle_yazhen",
        Xiranite => "xiranite",
        LiquidXiranite => "liquid_xiranite",
        XiraniteComponent => "xiranite_component",

        // ==================== 工业产物：武陵 v1.1（赤铜 / 污水 / 壤晶） ====================
        Sewage => "sewage",
        Cuprium => "cuprium",
        CupriumPowder => "cuprium_powder",
        CupriumBottle => "cuprium_bottle",
        CupriumPart => "cuprium_part",
        CupriumBottleJincao => "cuprium_bottle_jincao",
        CupriumBottleYazhen => "cuprium_bottle_yazhen",
        CupriumComponent => "cuprium_component",
        XirconEffluent => "xircon_effluent",
        InertXirconEffluent => "inert_xircon_effluent",
        Xircon => "xircon",

        // ==================== 工业产物：武陵 v1.2（沉积酸 / 重息壤 / 赫铜） ====================
        HeavyXiranite => "heavy_xiranite",
        LiquidHeavyXiranite => "liquid_heavy_xiranite",
        CupriumSolution => "cuprium_solution",
        RedCupriumSolution => "red_cuprium_solution",
        RedCuprium => "red_cuprium",
        RedCupriumBottle => "red_cuprium_bottle",
        RedCupriumPart => "red_cuprium_part",
        RedCupriumComponent => "red_cuprium_component",

        // ==================== 工业产物：武陵 v1.4（气体工业 / 灼铜） ====================
        Steam => "steam",
        Acridgen => "acridgen",
        CupriumJar => "cuprium_jar",
        FilterCore => "filter_core",
        HeavyXiragen => "heavy_xiragen",
        GasCuprium => "gas_cuprium",
        GasRedCuprium => "gas_red_cuprium",
        GasScorchedCuprium => "gas_scorched_cuprium",
        ScorchedCuprium => "scorched_cuprium",
        ScorchedCupriumPart => "scorched_cuprium_part",
        ScorchedCupriumComponent => "scorched_cuprium_component",

        // ==================== 工业产物：武陵 v1.7（明晦衡阵列 / 平衡炉 / 辉铜） ====================
        Luminarite => "luminarite",
        Turbidarite => "turbidarite",
        Equiranite => "equiranite",
        GasEquiranite => "gas_equiranite",
        LuminCuprium => "lumin_cuprium",
        TurbidCuprium => "turbid_cuprium",
        Equprium => "equprium",
        GasEquprium => "gas_equprium",
        LuminCupriumPart => "lumin_cuprium_part",
        TurbidCupriumPart => "turbid_cuprium_part",
        ClearBrightCupriumGas => "clear_bright_cuprium_gas",
        TurbidBrightCupriumGas => "turbid_bright_cuprium_gas",
        BrightCuprium => "bright_cuprium",
        BrightCupriumPart => "bright_cuprium_part",
        CupkgLuminariteComponent => "cupkg_luminarite_component",
        CupkgHeavyIc => "cupkg_heavy_ic",
        BrightCupriumCube => "bright_cuprium_cube",

        // ==================== 可用道具：四号谷地（低→高） ====================
        IndustrialExplosive => "industrial_explosive",
        BuckCapsule => "buck_capsule",
        CannedCitrome => "canned_citrome",
        LcValleyBattery => "lc_valley_battery",
        BuckCapsuleB => "buck_capsule_b",
        CannedCitromeB => "canned_citrome_b",
        ScValleyBattery => "sc_valley_battery",
        BuckCapsuleA => "buck_capsule_a",
        CannedCitromeA => "canned_citrome_a",
        HcValleyBattery => "hc_valley_battery",

        // ==================== 可用道具：武陵（v1.0 → v1.7） ====================
        JincaoDrink => "jincao_drink",
        YazhenSyringe => "yazhen_syringe",
        LcWulingBattery => "lc_wuling_battery",
        JincaoTea => "jincao_tea",
        YazhenSyringeA => "yazhen_syringe_a",
        ScWulingBattery => "sc_wuling_battery",
        HcWulingBattery => "hc_wuling_battery",
    }
}
