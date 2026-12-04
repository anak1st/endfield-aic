//! 物品强类型标识定义。

use crate::common::define_id_enum;

define_id_enum! {
    /// 物品强类型标识（采用游戏官方英文 `snake_case`）。
    pub enum ItemId {
        // 原始矿石
        OriginiumOre => "originium_ore",
        FerriumOre => "ferrium_ore",
        CupriumOre => "cuprium_ore",
        AmethystOre => "amethyst_ore",

        // 原始液体与气体
        CleanWater => "clean_water",
        PrecipitationAcid => "precipitation_acid",
        Sewage => "sewage",
        Xiragen => "xiragen",
        Inergen => "inergen",
        Acridgen => "acridgen",

        // 农作物与种子循环
        Sandleaf => "sandleaf",
        SandleafSeed => "sandleaf_seed",
        SandleafPowder => "sandleaf_powder",
        Jincao => "jincao",
        JincaoSeed => "jincao_seed",

        // 基础加工材料
        OriginiumPowder => "originium_powder",
        DenseOriginiumPowder => "dense_originium_powder",
        Ferrium => "ferrium",
        FerriumPowder => "ferrium_powder",
        Cuprium => "cuprium",
        CupriumPowder => "cuprium_powder",
        Carbon => "carbon",
        CarbonPowder => "carbon_powder",
        DenseCarbonPowder => "dense_carbon_powder",
        StabilizedCarbon => "stabilized_carbon",

        // 武陵息壤链路
        Xiranite => "xiranite",
        LiquidXiranite => "liquid_xiranite",
        HeavyXiranite => "heavy_xiranite",
        LiquidHeavyXiranite => "liquid_heavy_xiranite",
        XirconEffluent => "xircon_effluent",
        InertXirconEffluent => "inert_xircon_effluent",
        Xircon => "xircon",
        Luminarite => "luminarite",
        Turbidarite => "turbidarite",
        Equiranite => "equiranite",

        // 武陵赤铜与明晦阵列链路
        LuminCuprium => "lumin_cuprium",
        TurbidCuprium => "turbid_cuprium",
        Equprium => "equprium",
        LuminCupriumPart => "lumin_cuprium_part",
        TurbidCupriumPart => "turbid_cuprium_part",

        // 最终组件与电池
        CupkgLuminariteComponent => "cupkg_luminarite_component",
        CupkgHeavyIc => "cupkg_heavy_ic",
        LcWulingBattery => "lc_wuling_battery",
        ScWulingBattery => "sc_wuling_battery",
        HcWulingBattery => "hc_wuling_battery",
    }
}
