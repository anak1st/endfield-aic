//! 基于 `RegionSave` 的逐张纵向终端预览流水线（供 `aic sim preview` 与 `aic bp preview` 复用）。

use std::io::{self, IsTerminal};

use aic_sim::RegionSave;
use anyhow::Result;

use crate::cli::PreviewCommonArgs;
use crate::output::emit_text;
use crate::render::factory_map::{PreviewOptions, render_region_preview};

/// 对指定地区存档执行联合空间展开与校验，并按基地顺序逐张纵向渲染输出。
pub fn run_on_save(save: &RegionSave, title: &str, common: &PreviewCommonArgs) -> Result<()> {
    // 导出至文件或非交互管道输出时自动降级为无彩 ASCII 文本，终端交互默认输出半块 24-bit 彩图。
    let ascii = common.ascii || common.out.is_some() || !io::stdout().is_terminal();
    let inspected = save.inspect()?;
    let opts = PreviewOptions {
        layer: common.layer.into(),
        crop: common.crop,
        ascii,
    };
    let rendered = render_region_preview(title, save.region, &inspected, opts);
    emit_text(&rendered, common.out.as_deref(), "终端预览")
}
