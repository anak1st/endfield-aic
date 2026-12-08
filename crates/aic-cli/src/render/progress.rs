//! 终端仿真进度条绘制器（仅在交互式 `stderr` 下按节流频率刷新，结束时自动清行）。

use std::io::{self, IsTerminal, Write as _};
use std::time::{Duration, Instant};

use aic_sim::TICKS_PER_SEC;

/// 交互式终端仿真进度条控制器。
pub struct SimProgressBar {
    enabled: bool,
    started_at: Instant,
    last_draw: Option<Instant>,
}

impl SimProgressBar {
    /// 初始化进度条（仅当 `stderr` 连接到交互终端时启用绘制）。
    pub fn new() -> Self {
        Self {
            enabled: io::stderr().is_terminal(),
            started_at: Instant::now(),
            last_draw: None,
        }
    }

    /// 刷新当前推演进度（中间帧按 80ms 节流，首帧与末帧立即绘制）。
    pub fn update(&mut self, done: u64, total: u64) {
        if !self.enabled {
            return;
        }
        let now = Instant::now();
        if done > 0
            && done < total
            && let Some(prev) = self.last_draw
            && now.duration_since(prev) < Duration::from_millis(80)
        {
            return;
        }
        self.last_draw = Some(now);
        draw_progress_line(done, total, now.duration_since(self.started_at));
    }

    /// 清除进度条所在终端行，并返回本次仿真的真实耗时（毫秒）。
    pub fn finish(self) -> f64 {
        if self.enabled {
            let mut stderr = io::stderr().lock();
            let _ = write!(stderr, "\r\x1b[2K");
            let _ = stderr.flush();
        }
        self.started_at.elapsed().as_secs_f64() * 1000.0
    }
}

impl Default for SimProgressBar {
    fn default() -> Self {
        Self::new()
    }
}

/// 在当前行重绘单行进度条、仿真时间跨度、真实耗时与剩余预估时间。
fn draw_progress_line(done: u64, total: u64, elapsed: Duration) {
    const BAR_WIDTH: usize = 24;
    let ratio = if total == 0 {
        1.0
    } else {
        (done as f64 / total as f64).clamp(0.0, 1.0)
    };
    let filled = (ratio * BAR_WIDTH as f64).round() as usize;
    let bar = format!("{}{}", "█".repeat(filled), "░".repeat(BAR_WIDTH - filled));

    let done_secs = done / TICKS_PER_SEC;
    let total_secs = total / TICKS_PER_SEC;
    let sim_span = format_sim_progress(done_secs, total_secs);
    let elapsed_secs = elapsed.as_secs_f64();
    let eta = if done == 0 || elapsed_secs < 0.2 {
        "--".to_string()
    } else if done >= total {
        "0.0s".to_string()
    } else {
        let rem = elapsed_secs * (total - done) as f64 / done as f64;
        format_wall_secs(rem)
    };

    let mut stderr = io::stderr().lock();
    let _ = write!(
        stderr,
        "\r\x1b[2K仿真进度 [{bar}] {:5.1}% | {sim_span} | 已耗时 {} | 剩余 {eta}",
        ratio * 100.0,
        format_wall_secs(elapsed_secs)
    );
    let _ = stderr.flush();
}

fn format_sim_progress(done_secs: u64, total_secs: u64) -> String {
    if total_secs >= 3600 {
        format!(
            "{:.1}h/{:.1}h",
            done_secs as f64 / 3600.0,
            total_secs as f64 / 3600.0
        )
    } else if total_secs >= 60 {
        format!("{}m/{}m", done_secs / 60, total_secs / 60)
    } else {
        format!("{done_secs}s/{total_secs}s")
    }
}

fn format_wall_secs(secs: f64) -> String {
    if secs >= 60.0 {
        let total = secs.round() as u64;
        format!("{}m{:02}s", total / 60, total % 60)
    } else {
        format!("{secs:.1}s")
    }
}
