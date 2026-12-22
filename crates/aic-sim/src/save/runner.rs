//! 地区存档的校验、编译、恢复装填、推进仿真与运行态拍摄流水线。

use std::collections::BTreeMap;
use std::sync::Arc;

use aic_data::CATALOG;

use crate::compiler::{CompiledRegion, compile_region};
use crate::error::SimError;
use crate::factory::{BaseFactory, BaseGrid, ValidationReport, inspect_factory, validate_factory};
use crate::metrics::SimReport;
use crate::primitives::TICKS_PER_SEC;
use crate::save::capture::capture_world_snapshot;
use crate::save::restore::restore_world_snapshot;
use crate::save::schema::{RegionSave, SAVE_FORMAT_VERSION};
use crate::tick;
use crate::world::{SimOptions, SimWorld};

impl SimWorld {
    /// 拍摄当前世界实时物理态，并结合给定静态基地布局组装为可持久化的 `RegionSave`。
    pub fn capture_save(&self, bases: BTreeMap<String, BaseFactory>) -> RegionSave {
        let (warehouse, snapshot) = capture_world_snapshot(self);
        RegionSave {
            version: SAVE_FORMAT_VERSION,
            region: self.compiled.region,
            warehouse,
            bases,
            runtime: Some(snapshot),
        }
    }
}

impl RegionSave {
    /// 对存档内全部基地执行静态校验，按地区内置基地顺序返回报告列表。
    pub fn validate(&self) -> Result<Vec<ValidationReport>, SimError> {
        let ordered = self.ordered_bases()?;
        let mut reports = Vec::with_capacity(ordered.len());
        for (base, factory) in ordered {
            reports.push(validate_factory(base, factory)?);
        }
        Ok(reports)
    }

    /// 对存档内全部基地联合生成 2D 双层空间快照与静态校验报告（按地区内置基地顺序）。
    pub fn inspect(&self) -> Result<Vec<(BaseGrid, ValidationReport)>, SimError> {
        let ordered = self.ordered_bases()?;
        let mut out = Vec::with_capacity(ordered.len());
        for (base, factory) in ordered {
            out.push(inspect_factory(base, factory)?);
        }
        Ok(out)
    }

    /// 校验并编译存档内的全部基地，产出扁平仿真拓扑。
    pub fn compile(&self) -> Result<CompiledRegion, SimError> {
        let ordered = self.ordered_bases()?;
        compile_region(self.region, &ordered)
    }

    /// 编译存档、装填权威总仓库存并鲁棒恢复运行态快照，返回可直接推进的 `SimWorld`。
    pub fn into_world(&self, options: SimOptions) -> Result<SimWorld, SimError> {
        let compiled = Arc::new(self.compile()?);
        let mut world = SimWorld::new(compiled, options);

        // 1. 注入权威共享总仓库存并对超地区上限的异常值执行鲁棒裁剪与告警。
        apply_save_warehouse(&mut world, self);

        // 2. 若存档携带历史运行态快照，则按语义锚点鲁棒恢复至当前世界。
        if let Some(ref snap) = self.runtime {
            restore_world_snapshot(&mut world, snap);
        }

        Ok(world)
    }

    /// 从当前存档推进离散仿真，返回 `(稳态检测报告, 推进后的新存档)`。
    pub fn simulate(&self, options: SimOptions) -> Result<(SimReport, RegionSave), SimError> {
        self.simulate_with_progress(options, |_, _| {})
    }

    /// 从当前存档推进离散仿真，并通过回调持续汇报 `(已完成步数, 总步数)`，
    /// 返回 `(稳态检测报告, 推进后的新存档)`。
    ///
    /// 预热（`options.warmup_secs`）仅作为观测统计窗口的起始过滤边界，完全不干扰物理世界演化或导出存档。
    pub fn simulate_with_progress<F>(
        &self,
        options: SimOptions,
        mut on_progress: F,
    ) -> Result<(SimReport, RegionSave), SimError>
    where
        F: FnMut(u64, u64),
    {
        let total_ticks = options.duration_secs * TICKS_PER_SEC;
        let warmup_ticks = (options.warmup_secs * TICKS_PER_SEC).min(total_ticks);
        let warmup_secs = options.warmup_secs;

        let mut world = self.into_world(options)?;

        // 预热仅控制稳态指标观测窗口的开启时机，完全不影响 tick 物理演化。
        if warmup_ticks == 0 {
            world.begin_measure_window();
        } else {
            world.set_measuring(false);
        }

        let report_step = (total_ticks / 200).clamp(1, 1200);
        let mut executed_ticks = 0u64;
        on_progress(0, total_ticks);

        for step in 0..total_ticks {
            if warmup_ticks > 0 && step == warmup_ticks {
                world.begin_measure_window();
            }
            let keep_running = tick::tick_step(&mut world);
            let done = step + 1;
            if !keep_running {
                on_progress(executed_ticks, total_ticks);
                break;
            }
            executed_ticks = done;
            if done % report_step == 0 || done == total_ticks {
                on_progress(done, total_ticks);
            }
        }

        let report = SimReport::from_world(&world, executed_ticks, warmup_secs);
        let next_save = world.capture_save(self.bases.clone());
        Ok((report, next_save))
    }
}

/// 将存档与运行参数中的共享总仓库存装填至 `SimWorld`，并对溢出值执行安全裁剪与告警。
fn apply_save_warehouse(world: &mut SimWorld, save: &RegionSave) {
    let cap = world.warehouse_cap;
    if save.runtime.is_some() {
        // 续跑存档：以 `save.warehouse` 作为实时权威库存，不重复注入基地冷启动初装底料。
        world.warehouse.fill(0);
    }

    for (&item, &count) in &save.warehouse {
        if count > cap {
            world.restore_warnings.push(format!(
                "存档恢复：共享总仓「{}」库存 {count} 超出地区上限 {cap}，已裁剪至上限",
                CATALOG.item(item).name
            ));
            world.warehouse[item.index()] = cap;
        } else if save.runtime.is_some() {
            world.warehouse[item.index()] = count;
        } else {
            let cur = world.warehouse[item.index()];
            world.warehouse[item.index()] = cur.max(count);
        }
    }

    for (&item, &count) in &world.options.initial_warehouse_override {
        if count > cap {
            world.restore_warnings.push(format!(
                "运行参数注入：共享总仓「{}」库存 {count} 超出地区上限 {cap}，已裁剪至上限",
                CATALOG.item(item).name
            ));
        }
        world.warehouse[item.index()] = count.min(cap);
    }

    world
        .warehouse_at_measure_start
        .clone_from(&world.warehouse);
}
