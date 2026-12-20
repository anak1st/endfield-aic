//! 2Hz 固定步长三阶段离散推演引擎模块。
//!
//! 职责拆分：
//! - `begin`（Phase A）：实时电网校验、周期资源配额、暗管传输、冷却刷新、配方推进结算与反应池阻塞清槽；
//! - `transfer`（Phase B）：逆拓扑推拉分层物流调度、路径段内移、汇流 Pull、设备端口收发与离队事件登记；
//! - `finish`（Phase C）：物流后补结算、激活续期、空转设备锁料开机、
//!   10s 储存箱上传、重建供应端口任务交付与 5×5 阵列原地转化。

mod begin;
mod finish;
mod transfer;

use crate::ledger::{LedgerEvent, Meter};
use crate::world::SimWorld;

/// 推进一个离散 tick（0.5 秒）；返回 `false` 表示因不可恢复的电网断电提前终止仿真。
///
/// 本函数仅负责纯粹的物理世界推进，不感知外部预热边界；若观测窗口已开启，
/// 则通过 `Meter` 同步累加统计样本。执行顺序：
/// 1. Phase A（`begin`）：电网校验、资源补给、暗管搬运、冷却递减、配方到期结算与反应池阻塞清槽；
/// 2. Phase B（`transfer`）：按逆拓扑推拉调度表执行全网物流与设备端口收发；
/// 3. Phase C（`finish`）：物流后补结算、激活续期、空转开机、
///    协议储存箱上传、重建供应端口周期交付与阵列原地转化；
/// 4. 若处于观测窗口内则记录功率与断电样本，并递增全局拍号。
pub fn tick_step(world: &mut SimWorld) -> bool {
    world.departed_items.clear();
    let meter = Meter::new(world.measuring());
    begin::tick_begin(world, meter);
    if world.terminated_by_blackout {
        return false;
    }

    transfer::tick_transfer(world, meter);
    finish::tick_finish(world, meter);

    let power_generation_w = world.current_power_generation();
    let power_outage = world.power_outage;
    meter.record(
        &mut world.metrics,
        LedgerEvent::Tick {
            power_generation_w,
            power_outage,
        },
    );
    world.tick += 1;
    true
}
