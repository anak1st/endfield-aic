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
        WaterClean => "water_clean",
        Jincao => "jincao",
        Yazhen => "yazhen",
        CupriumOre => "cuprium_ore",
        AcidPrecipitation => "acid_precipitation",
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
        BuckflowerPowderGround => "buckflower_powder_ground",
        CitromePowderGround => "citrome_powder_ground",
        OriginiumPowderDense => "originium_powder_dense",
        OrigocrustPowderDense => "origocrust_powder_dense",
        OrigocrustPacked => "origocrust_packed",
        CrystonPowder => "cryston_powder",
        CrystonFiber => "cryston_fiber",
        CrystonBottle => "cryston_bottle",
        CrystonPart => "cryston_part",
        CrystonComponent => "cryston_component",
        FerriumPowderDense => "ferrium_powder_dense",
        Steel => "steel",
        SteelPart => "steel_part",
        SteelBottle => "steel_bottle",
        CarbonPowderDense => "carbon_powder_dense",
        CarbonStabilized => "carbon_stabilized",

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
        XiraniteLiquid => "xiranite_liquid",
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
        XirconEffluentInert => "xircon_effluent_inert",
        Xircon => "xircon",

        // ==================== 工业产物：武陵 v1.2（沉积酸 / 重息壤 / 赫铜） ====================
        XiraniteHeavy => "xiranite_heavy",
        XiraniteHeavyLiquid => "xiranite_heavy_liquid",
        CupriumSolution => "cuprium_solution",
        CupriumRedSolution => "cuprium_red_solution",
        CupriumRed => "cuprium_red",
        CupriumRedBottle => "cuprium_red_bottle",
        CupriumRedPart => "cuprium_red_part",
        CupriumRedComponent => "cuprium_red_component",

        // ==================== 工业产物：武陵 v1.4（气体工业 / 灼铜） ====================
        Steam => "steam",
        Acridgen => "acridgen",
        CupriumJar => "cuprium_jar",
        FilterCore => "filter_core",
        XiragenHeavy => "xiragen_heavy",
        CupriumGas => "cuprium_gas",
        CupriumRedGas => "cuprium_red_gas",
        CupriumScorchedGas => "cuprium_scorched_gas",
        CupriumScorched => "cuprium_scorched",
        CupriumScorchedPart => "cuprium_scorched_part",
        CupriumScorchedComponent => "cuprium_scorched_component",

        // ==================== 工业产物：武陵 v1.7（明晦衡阵列 / 平衡炉 / 辉铜） ====================
        Luminarite => "luminarite",
        Turbidarite => "turbidarite",
        Equiranite => "equiranite",
        EquiraniteGas => "equiranite_gas",
        CupriumLumin => "cuprium_lumin",
        CupriumTurbid => "cuprium_turbid",
        Equprium => "equprium",
        EqupriumGas => "equprium_gas",
        CupriumLuminPart => "cuprium_lumin_part",
        CupriumTurbidPart => "cuprium_turbid_part",
        CupriumBrightGasClear => "cuprium_bright_gas_clear",
        CupriumBrightGasTurbid => "cuprium_bright_gas_turbid",
        CupriumBright => "cuprium_bright",
        CupriumBrightPart => "cuprium_bright_part",
        CupkgLuminariteComponent => "cupkg_luminarite_component",
        CupkgHeavyIc => "cupkg_heavy_ic",
        CupriumBrightCube => "cuprium_bright_cube",

        // ==================== 可用道具：四号谷地（低→高） ====================
        IndustrialExplosive => "industrial_explosive",
        BuckCapsule => "buck_capsule",
        CitromeCanned => "citrome_canned",
        BatteryValleyLc => "battery_valley_lc",
        BuckCapsuleB => "buck_capsule_b",
        CitromeCannedB => "citrome_canned_b",
        BatteryValleySc => "battery_valley_sc",
        BuckCapsuleA => "buck_capsule_a",
        CitromeCannedA => "citrome_canned_a",
        BatteryValleyHc => "battery_valley_hc",

        // ==================== 可用道具：武陵（v1.0 → v1.7） ====================
        JincaoDrink => "jincao_drink",
        YazhenSyringe => "yazhen_syringe",
        BatteryWulingLc => "battery_wuling_lc",
        JincaoTea => "jincao_tea",
        YazhenSyringeA => "yazhen_syringe_a",
        BatteryWulingSc => "battery_wuling_sc",
        BatteryWulingHc => "battery_wuling_hc",
    }
}
