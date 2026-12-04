//! 强类型标识枚举定义。
//!
//! 所有物品、建筑、配方、地区均使用官方英文 `snake_case` 作为稳定字符串标识，
//! 同时枚举判别值可直接作为紧凑数组下标（`index()`），避免在热循环中进行哈希查找。

use serde::{Deserialize, Serialize};
use std::fmt;

/// 声明强类型标识枚举的内部宏。
///
/// 自动生成：
/// - `ALL`：按注册顺序排列的全量枚举切片，方便穷举与完整性自检；
/// - `COUNT`：枚举项总数，可用于编译期定长数组；
/// - `as_str` / `from_slug` / `Display`：与 `serde(rename_all = "snake_case")` 保持一致的字符串互转；
/// - `index`：将枚举值转为 `usize` 索引。
macro_rules! define_id_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $(
                $variant:ident => $slug:literal
            ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum $name {
            $($variant),*
        }

        impl $name {
            /// 全量枚举项切片（按定义顺序）。
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];
            /// 枚举项总数。
            pub const COUNT: usize = Self::ALL.len();

            /// 返回与官方英文对应的稳定 `snake_case` 标识字符串。
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $slug),*
                }
            }

            /// 返回连续的 `usize` 数组下标，便于在规划与仿真热路径上用数组直寻。
            pub const fn index(self) -> usize {
                self as usize
            }

            /// 按精确的 `snake_case` 字符串反查枚举项。
            pub fn from_slug(slug: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|id| id.as_str() == slug)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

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

define_id_enum! {
    /// 建筑与设备强类型标识（采用游戏官方英文 `snake_case`）。
    pub enum BuildingId {
        // 资源开采
        ElectricMiningRig => "electric_mining_rig",
        ElectricMiningRigMk2 => "electric_mining_rig_mk2",
        HydroMiningRig => "hydro_mining_rig",
        FluidPump => "fluid_pump",
        AcidResistantPumpMk2 => "acid_resistant_pump_mk2",
        GasExtractor => "gas_extractor",

        // 基础生产
        RefiningUnit => "refining_unit",
        ShreddingUnit => "shredding_unit",
        GrindingUnit => "grinding_unit",
        PlantingUnit => "planting_unit",
        SeedPickingUnit => "seed_picking_unit",
        FittingUnit => "fitting_unit",
        PackagingUnit => "packaging_unit",

        // 合成制造
        ForgeOfTheSky => "forge_of_the_sky",
        ReactorCrucible => "reactor_crucible",
        ExpandedCrucible => "expanded_crucible",
        PurificationUnit => "purification_unit",
        FluidGasTransmutingUnit => "fluid_gas_transmuting_unit",
        SolidGasTransmutingUnit => "solid_gas_transmuting_unit",
        ForgeOfEquilibrium => "forge_of_equilibrium",
        WasteTreatmentUnit => "waste_treatment_unit",

        // 功能设备（阵列与环境发生器）
        LArrayT4 => "l_array_t4",
        TArrayT4 => "t_array_t4",
        EArrayT2 => "e_array_t2",
        GasDispersingUnit => "gas_dispersing_unit",
        BipolarForgeOfLuminance => "bipolar_forge_of_luminance",

        // 电力供应
        ThermalBank => "thermal_bank",

        // 仓库存取与物流设备
        ProtocolCore => "protocol_core",
        TransportBelt => "transport_belt",
        Pipe => "pipe",
        BeltSplitter => "belt_splitter",
        BeltConverger => "belt_converger",
        PipeSplitter => "pipe_splitter",
        PipeConverger => "pipe_converger",
        PipeAdmission => "pipe_admission",
    }
}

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

define_id_enum! {
    /// 地区强类型标识。
    pub enum RegionId {
        Wuling => "wuling",
        ValleyIv => "valley_iv",
    }
}
