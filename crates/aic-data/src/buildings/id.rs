//! 建筑与设备强类型标识定义（按官方分类、四号谷地低→高、再武陵 v1.0 → v1.7 任务引入顺序排列）。

use crate::common::define_id_enum;

define_id_enum! {
    /// 建筑与设备强类型标识（采用游戏官方英文 `snake_case`）。
    pub enum BuildingId {
        // 物流设备（四号谷地传送带系 → 武陵管道系）
        Belt => "belt",
        BeltSplitter => "belt_splitter",
        BeltConverger => "belt_converger",
        BeltConnector => "belt_connector",
        BeltAdmission => "belt_admission",
        Pipe => "pipe",
        PipeSplitter => "pipe_splitter",
        PipeConverger => "pipe_converger",
        PipeConnector => "pipe_connector",
        PipeAdmission => "pipe_admission",

        // 资源开采（四号谷地矿机 → 武陵水泵/给水器/水驱/耐酸泵/气泵/净水节点）
        MiningRigElectric => "mining_rig_electric",
        MiningRigElectricMk2 => "mining_rig_electric_mk2",
        PumpFluid => "pump_fluid",
        FluidDumper => "fluid_dumper",
        MiningRigHydro => "mining_rig_hydro",
        PumpAcidMk2 => "pump_acid_mk2",
        PumpGas => "pump_gas",
        WaterPurifierNode => "water_purifier_node",

        // 仓库存取
        ProtocolCore => "protocol_core",
        ProtocolCoreSub => "protocol_core_sub",
        ProtocolStash => "protocol_stash",
        WarehouseBusSource => "warehouse_bus_source",
        WarehouseBusSegment => "warehouse_bus_segment",
        WarehouseLoader => "warehouse_loader",
        WarehouseUnloader => "warehouse_unloader",
        // 暗管物流（归属物流设备，不接入共享总仓）
        ConduitInlet => "conduit_inlet",
        ConduitOutlet => "conduit_outlet",
        ConduitInletManifold => "conduit_inlet_manifold",
        ConduitOutletManifold => "conduit_outlet_manifold",
        // 本地存储与重建供应
        TankLiquid => "tank_liquid",
        TankGas => "tank_gas",
        RebuildingSupplyPort => "rebuilding_supply_port",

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
        DismantlingUnit => "dismantling_unit",
        ReactorCrucible => "reactor_crucible",
        ForgeOfTheSky => "forge_of_the_sky",
        ReactorCrucibleExpanded => "reactor_crucible_expanded",
        PurificationUnit => "purification_unit",
        TransmutingUnitSolidGas => "transmuting_unit_solid_gas",
        GasReactor => "gas_reactor",
        TransmutingUnitFluidGas => "transmuting_unit_fluid_gas",
        ForgeOfEquilibrium => "forge_of_equilibrium",

        // 电力供应
        RelayTower => "relay_tower",
        RelayTowerXiranite => "relay_tower_xiranite",
        RelayPole => "relay_pole",
        RelayPoleXiranite => "relay_pole_xiranite",
        ThermalBank => "thermal_bank",

        // 功能设备（武陵 v1.4 环境散布 → v1.7 明晦投影与阵列）
        GasDispersingUnit => "gas_dispersing_unit",
        ForgeOfLuminance => "forge_of_luminance",
        ForgeOfLuminanceBipolar => "forge_of_luminance_bipolar",
        ArrayLightT1 => "array_light_t1",
        ArrayLightT2 => "array_light_t2",
        ArrayLightT3 => "array_light_t3",
        ArrayLightT4 => "array_light_t4",
        ArrayDarkT1 => "array_dark_t1",
        ArrayDarkT2 => "array_dark_t2",
        ArrayDarkT3 => "array_dark_t3",
        ArrayDarkT4 => "array_dark_t4",
        ArrayEquilibriumT1 => "array_equilibrium_t1",
        ArrayEquilibriumT2 => "array_equilibrium_t2",
    }
}
