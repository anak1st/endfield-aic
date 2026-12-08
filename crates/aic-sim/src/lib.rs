//! `aic-sim` —— 终末地工业基地实体工厂校验与 2Hz 固定步长离散仿真内核。
//!
//! 本 crate 独立于蓝图插件，直接围绕基地实体建设状态（`BaseFactory`）工作：
//! - 维护单座基地实体建设结构与 2D 双层空间展开快照（`factory` / `BaseGrid`）；
//! - 双层空间碰撞（地面层 + 高架管道层）、端口对接与地区上限静态校验（`factory::factory_validate`）；
//! - 将多座基地编译为扁平整数索引拓扑（`compiler::region_compile`）；
//! - 推进 2Hz 三阶段离散仿真并产出稳态流量、利用率与爆仓诊断报表（`world` / `tick` / `metrics`）。

pub mod compiler;
pub mod error;
pub mod factory;
pub mod metrics;
pub mod tick;
pub mod world;

use aic_data::{BaseAreaDef, RegionId};

pub use compiler::{CompiledRegion, region_compile};
pub use error::SimError;
pub use factory::{
    BaseFactory, BaseGrid, BuildingPlacement, GridBuilding, GroundCell, PathSegment, PipeCell,
    ValidationReport, factory_validate,
};
pub use metrics::{BaseSummary, ItemFlowStat, MachineUtilization, SimReport};
pub use world::{FullWarehousePolicy, PowerMode, SimOptions, SimWorld, TICKS_PER_SEC};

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
    mut on_progress: F,
) -> Result<SimReport, SimError>
where
    F: FnMut(u64, u64),
{
    let compiled = region_compile(region, bases)?;
    let total_ticks = options.duration_secs * TICKS_PER_SEC;
    let mut world = SimWorld::new(&compiled, options);
    let report_step = (total_ticks / 200).clamp(1, 1200);

    on_progress(0, total_ticks);
    for done in 1..=total_ticks {
        let keep_running = tick::tick_step(&mut world);
        if !keep_running {
            on_progress(done, total_ticks);
            break;
        }
        if done % report_step == 0 || done == total_ticks {
            on_progress(done, total_ticks);
        }
    }
    Ok(SimReport::from_world(&world))
}
