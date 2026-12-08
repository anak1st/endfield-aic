//! `aic sim info`：读取并展示地区存档当前时刻、基地概览与共享总仓库存。

use std::path::Path;

use aic_sim::RegionSave;
use anyhow::Result;

use crate::output::emit_text;
use crate::render::sim_report::render_save_info;

/// 渲染并输出地区存档状态概览。
pub fn run_on_save(save: &RegionSave, out: Option<&Path>) -> Result<()> {
    let summary = save.summary()?;
    let rendered = render_save_info(&summary);
    emit_text(&rendered, out, "存档概览")
}
