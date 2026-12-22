//! `aic-sim` —— 终末地工业基地校验、地区存档与 2Hz 离散仿真内核。
//!
//! 本 crate 独立于蓝图模块，直接围绕地区存档（`RegionSave`）与基地工厂（`BaseFactory`）工作：
//! - 维护单座基地建设状态与双层网格快照（`factory`）；
//! - 校验双层碰撞、端口对接、供电覆盖与地区上限（`factory::validate_factory`）；
//! - 将多座基地编译为紧凑索引拓扑（`compiler`）；
//! - 提供「存档 → 推进 → 新存档」的确定性仿真与容错恢复（`save` / `world` / `tick` / `metrics`）。

pub mod compiler;
pub mod error;
pub mod factory;
pub mod formation;
mod ledger;
pub mod metrics;
pub mod primitives;
pub mod save;
pub mod tick;
pub mod world;

use aic_data::{BaseAreaDef, RegionId};

pub use compiler::{CompiledRegion, compile_region};
pub use error::SimError;
pub use factory::{
    BaseFactory, BaseGrid, BuildingPlacement, GridBuilding, GroundCell, IssueCode, IssueSeverity,
    PathSegment, PipeCell, ValidationIssue, ValidationReport, inspect_factory, validate_factory,
};
pub use formation::{FormationLayers, FormationState, active_layers, theoretical_layers};
pub use metrics::{BaseSummary, ItemFlowStat, MachineUtilization, SimReport};
pub use save::{
    ActiveChannelSnapshot, CellSnapshot, DeviceSnapshot, NodeSnapshot, QuotaSnapshot, RegionSave,
    SAVE_FORMAT_VERSION, SaveBaseSummary, SaveSummary, SlotSnapshot, WorldSnapshot,
    atomic_write_string,
};
pub use world::{
    DEFAULT_STOCHASTIC_SEED, DeviceBufferPool, DeviceMetrics, FullWarehousePolicy, PowerMode,
    REACTOR_MAX_RECENT_RECIPES, RECENT_RECIPE_TTL_TICKS, RecentRecipe, SimOptions, SimWorld,
    TICKS_PER_SEC,
};

/// 编译并运行整套地区多基地离散仿真，返回稳态诊断报表。
pub fn simulate_region(
    region: RegionId,
    bases: &[(&BaseAreaDef, &BaseFactory)],
    options: SimOptions,
) -> Result<SimReport, SimError> {
    simulate_region_with_progress(region, bases, options, |_, _| {})
}

/// 编译并运行整套地区多基地离散仿真，并通过回调持续汇报 `(已完成步数, 总步数)`。
pub fn simulate_region_with_progress<F>(
    region: RegionId,
    bases: &[(&BaseAreaDef, &BaseFactory)],
    options: SimOptions,
    on_progress: F,
) -> Result<SimReport, SimError>
where
    F: FnMut(u64, u64),
{
    let save = RegionSave::from_bases(region, bases);
    let (report, _) = save.simulate_with_progress(options, on_progress)?;
    Ok(report)
}
