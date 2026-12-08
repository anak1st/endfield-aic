//! `aic blueprint preview`：按基地顺序逐张纵向终端预览。

use std::fs;
use std::io::{self, IsTerminal};

use aic_blueprint::load_region_blueprints;
use aic_data::CATALOG;
use aic_sim::{BaseGrid, factory_validate};
use anyhow::{Context, Result, anyhow};

use crate::cli::BlueprintPreviewArgs;
use crate::render::blueprint_map::{CropRect, PreviewLayer, PreviewOptions, render_base_preview};

/// 在终端按基地顺序逐张纵向预览蓝图（不横向并排；含高架管道时默认分出地面与管道两张图）。
pub fn run(args: &BlueprintPreviewArgs) -> Result<()> {
    let layer = PreviewLayer::parse(&args.layer).map_err(|e| anyhow!("{e}"))?;
    let crop = args
        .crop
        .as_deref()
        .map(CropRect::parse)
        .transpose()
        .map_err(|e| anyhow!("{e}"))?;
    // 导出到文件或非交互管道输出时采用无彩 ASCII 文本，终端交互输出默认使用半块 24-bit 彩图。
    let ascii = args.ascii || args.out.is_some() || !io::stdout().is_terminal();

    let loaded = load_region_blueprints(
        &args.target.path,
        args.target.region.as_deref(),
        args.target.zone.as_deref(),
    )?;
    let region_def = CATALOG.region(loaded.region);
    let factories = loaded.to_factories();

    let opts = PreviewOptions { layer, crop, ascii };
    let mut rendered = format!(
        "蓝图终端预览 · 地区：{}（{}）· 共 {} 座基地\n\n",
        region_def.name,
        loaded.region,
        factories.len()
    );
    for (idx, (base, factory)) in factories.iter().enumerate() {
        if idx > 0 {
            rendered.push('\n');
        }
        let report = factory_validate(base, factory)?;
        let grid = BaseGrid::from_base(base, factory)?;
        rendered.push_str(&render_base_preview(&grid, &report, opts));
    }

    if let Some(ref out_path) = args.out {
        fs::write(out_path, &rendered)
            .with_context(|| format!("写入预览文件失败：{}", out_path.display()))?;
        println!("蓝图预览已导出至：{}", out_path.display());
    } else {
        print!("{rendered}");
    }
    Ok(())
}
