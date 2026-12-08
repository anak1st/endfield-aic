//! 基于 `RegionSave` 的离散仿真「存档 → 存档」推演流水线（供 `aic sim run` 与 `aic bp sim` 复用）。

use aic_sim::{RegionSave, SimOptions};
use anyhow::{Result, bail};

use crate::cli::SimRunCommonArgs;
use crate::output::emit_text;
use crate::render::progress::SimProgressBar;
use crate::render::sim_report::render_sim_report;

/// 从给定地区存档推进 2Hz 离散仿真，输出稳态检测报告并按需将推进后状态导出为新存档。
pub fn run_on_save(save: &RegionSave, common: &SimRunCommonArgs) -> Result<()> {
    let duration_secs = common.duration;
    // 预热仅控制稳态检测的报告统计窗口，不影响物理推进或导出存档：
    // - 显式指定 `--warmup` 时严格遵循；
    // - 省略时：初始冷启动存档在总时长大于 1h 时默认剔除前 1h，否则 0s；续跑存档默认 0s。
    let warmup_secs = match common.warmup {
        Some(w) => w,
        None if save.runtime.is_none() && duration_secs > 3600 => 3600,
        None => 0,
    };
    if warmup_secs >= duration_secs {
        bail!("预热时长（{warmup_secs}s）必须小于本次推演时长（{duration_secs}s）");
    }

    let options = SimOptions {
        duration_secs,
        warmup_secs,
        power_mode: common.power_mode.into(),
        warehouse_policy: common.policy.into(),
        ..SimOptions::default()
    };

    let mut progress = SimProgressBar::new();
    let result = save.simulate_with_progress(options, |done, total| progress.update(done, total));
    let elapsed_ms = progress.finish();
    let (report, next_save) = result?;

    if let Some(ref save_out) = common.save_out {
        next_save.save_to_file(save_out)?;
        eprintln!("推进后存档已保存至：{}", save_out.display());
    }

    let rendered = render_sim_report(&report, elapsed_ms);
    emit_text(&rendered, common.out.as_deref(), "仿真报告")
}
