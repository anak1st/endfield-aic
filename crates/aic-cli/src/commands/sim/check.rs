//! 基于 `RegionSave` 的静态校验执行流水线（供 `aic sim check` 与 `aic bp check` 复用）。

use aic_sim::RegionSave;
use anyhow::{Result, bail};

use crate::cli::CheckCommonArgs;
use crate::output::emit_text;
use crate::render::check_report::render_check_report;

/// 对指定地区存档执行静态校验，输出汇总表并在存在阻塞性错误时返回错误。
pub fn run_on_save(save: &RegionSave, title: &str, common: &CheckCommonArgs) -> Result<()> {
    let reports = save.validate()?;
    let (rendered, total_errors) = render_check_report(title, save.region, &reports);
    emit_text(&rendered, common.out.as_deref(), "静态校验报告")?;
    if total_errors > 0 {
        bail!("{title}未通过（共 {total_errors} 处错误）");
    }
    Ok(())
}
