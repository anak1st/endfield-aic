//! 建筑与设备强类型标识定义（按官方分类、四号谷地低→高、再武陵 v1.0 → v1.7 任务引入顺序排列）。

use crate::common::define_id_enum;

define_id_enum! {
    /// 建筑与设备强类型标识（采用游戏官方英文 `snake_case`）。
    pub enum BuildingId {
        // 物流设备（四号谷地传送带系 → 武陵管道系）
        TransportBelt => "transport_belt",
        BeltSplitter => "belt_splitter",
        BeltConverger => "belt_converger",
        Pipe => "pipe",
        PipeSplitter => "pipe_splitter",
        PipeConverger => "pipe_converger",
        PipeAdmission => "pipe_admission",

        // 资源开采（四号谷地矿机 → 武陵水泵/水驱/耐酸泵/气泵）
        ElectricMiningRig => "electric_mining_rig",
        ElectricMiningRigMk2 => "electric_mining_rig_mk2",
        FluidPump => "fluid_pump",
        HydroMiningRig => "hydro_mining_rig",
        AcidResistantPumpMk2 => "acid_resistant_pump_mk2",
        GasExtractor => "gas_extractor",

        // 仓库存取
        ProtocolCore => "protocol_core",

        // 基础生产（四号谷地低→高 → 武陵废料处理机）
        RefiningUnit => "refining_unit",
        ShreddingUnit => "shredding_unit",
        FittingUnit => "fitting_unit",
        MouldingUnit => "moulding_unit",
        SeedPickingUnit => "seed_picking_unit",
        PlantingUnit => "planting_unit",
        WasteTreatmentUnit => "waste_treatment_unit",

        // 合成制造（四号谷地低→高 → 武陵 v1.0 → v1.7）
        GearAssemblyUnit => "gear_assembly_unit",
        FillingUnit => "filling_unit",
        PackagingUnit => "packaging_unit",
        GrindingUnit => "grinding_unit",
        ReactorCrucible => "reactor_crucible",
        ForgeOfTheSky => "forge_of_the_sky",
        ExpandedCrucible => "expanded_crucible",
        PurificationUnit => "purification_unit",
        SolidGasTransmutingUnit => "solid_gas_transmuting_unit",
        GasReactor => "gas_reactor",
        FluidGasTransmutingUnit => "fluid_gas_transmuting_unit",
        ForgeOfEquilibrium => "forge_of_equilibrium",

        // 电力供应
        ThermalBank => "thermal_bank",

        // 功能设备（武陵 v1.4 环境散布 → v1.7 明晦投影与阵列）
        GasDispersingUnit => "gas_dispersing_unit",
        BipolarForgeOfLuminance => "bipolar_forge_of_luminance",
        LArrayT4 => "l_array_t4",
        TArrayT4 => "t_array_t4",
        EArrayT2 => "e_array_t2",
    }
}
