//! 2Hz 固定步长三阶段离散推演引擎模块。
//!
//! 职责拆分：
//! - `begin`（Phase A）：周期资源配额、实时电网校验、暗管传输、冷却刷新、配方结算与反应池阻塞清槽；
//! - `transfer`（Phase B）：逆拓扑推拉分层物流调度、路径段内移、汇流 Pull 与设备端口收发；
//! - `finish`（Phase C）：激活通道续期、空转设备锁料开机、10s 储存箱积压上传与 5×5 阵列原地转化。

mod begin;
mod finish;
mod transfer;

use crate::world::SimWorld;

/// 推进一个离散 tick（0.5 秒）；返回 `false` 表示因不可恢复的电网断电提前终止仿真。
///
/// 执行顺序：
/// 1. 若恰到达预热边界，重置统计窗口并拍摄总仓快照；
/// 2. Phase A（`begin`）：资源补给、电网校验、暗管搬运、冷却递减、配方到期结算与反应池阻塞清槽；
/// 3. Phase B（`transfer`）：按逆拓扑推拉调度表执行全网物流与设备端口收发；
/// 4. Phase C（`finish`）：激活续期、空转开机、协议储存箱周期上传与阵列原地转化；
/// 5. 若处于统计窗口内则记录功率与断电样本，并递增全局拍号。
pub fn tick_step(world: &mut SimWorld<'_>) -> bool {
    if world.tick == world.warmup_ticks {
        world.metrics.reset();
        for d in &mut world.devices {
            d.working_ticks = 0;
            d.blocked_ticks = 0;
            d.completed_cycles = 0;
            d.overflow_cleared = 0;
        }
        world.warehouse_at_warmup.clone_from(&world.warehouse);
    }

    begin::tick_begin(world);
    if world.terminated_by_blackout {
        return false;
    }

    transfer::tick_transfer(world);
    finish::tick_finish(world);

    if world.in_measure_window() {
        world.metrics.ticks += 1;
        world.metrics.total_power_gen_ticks += world.current_power_generation() as u64;
        if world.power_outage {
            world.metrics.blackout_ticks += 1;
        }
    }
    world.tick += 1;
    true
}
