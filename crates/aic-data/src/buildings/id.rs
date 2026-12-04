//! 建筑与设备强类型标识定义。

use crate::common::define_id_enum;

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
