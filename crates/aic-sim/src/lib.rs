//! `aic-sim` —— 终末地工业基地实体工厂校验、存档快照与 2Hz 固定步长离散仿真内核。
//!
//! 本 crate 独立于蓝图插件，直接围绕地区存档（`RegionSave`）与基地实体建设状态（`BaseFactory`）工作：
//! - 维护单座基地实体建设结构与 2D 双层空间展开快照（`factory` / `BaseGrid` / `factory_inspect`）；
//! - 双层空间碰撞（地面层 + 高架管道层）、端口对接与地区上限静态校验（`factory::factory_validate`）；
//! - 将多座基地编译为扁平整数索引拓扑（`compiler::region_compile`）；
//! - 提供「存档 → 推进 → 新存档」的确定性离散仿真流水线与面向手工编辑存档的鲁棒恢复能力（`save` / `world` / `tick` / `metrics`）。

pub mod compiler;
pub mod error;
pub mod factory;
pub mod metrics;
pub mod save;
pub mod tick;
pub mod world;

use aic_data::{BaseAreaDef, RegionId};

pub use compiler::{CompiledRegion, region_compile};
pub use error::SimError;
pub use factory::{
    BaseFactory, BaseGrid, BuildingPlacement, GridBuilding, GroundCell, PathSegment, PipeCell,
    ValidationReport, factory_inspect, factory_validate,
};
pub use metrics::{BaseSummary, ItemFlowStat, MachineUtilization, SimReport};
pub use save::{
    ActiveChannelSnapshot, CellSnapshot, DeviceSnapshot, FormationSnapshot, NodeSnapshot,
    QuotaSnapshot, RegionSave, SAVE_FORMAT_VERSION, SaveBaseSummary, SaveSummary, SlotSnapshot,
    WorldSnapshot,
};
pub use world::{
    DeviceMetrics, FullWarehousePolicy, PowerMode, SimOptions, SimWorld, TICKS_PER_SEC,
};

/// 编译并运行整套地区多基地离散仿真，返回稳态诊断报表。
pub fn region_simulate(
    region: RegionId,
    bases: &[(&BaseAreaDef, &BaseFactory)],
    options: SimOptions,
) -> Result<SimReport, SimError> {
    region_simulate_with_progress(region, bases, options, |_, _| {})
}

/// 编译并运行整套地区多基地离散仿真，并通过回调持续汇报 `(已完成步数, 总步数)`。
pub fn region_simulate_with_progress<F>(
    region: RegionId,
    bases: &[(&BaseAreaDef, &BaseFactory)],
    options: SimOptions,
    on_progress: F,
) -> Result<SimReport, SimError>
where
    F: FnMut(u64, u64),
{
    let save = RegionSave::from_bases(region, bases);
    let (report, _next_save) = save.simulate_with_progress(options, on_progress)?;
    Ok(report)
}
