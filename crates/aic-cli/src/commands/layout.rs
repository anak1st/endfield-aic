//! `aic layout` 子命令：静态校验基地 2D 网格布局并展示空间利用率与诊断。

use std::fs;
use std::path::{Path, PathBuf};

use aic_data::{BaseAreaDef, CATALOG, RegionId};
use aic_sim::{BaseLayout, layout_validate};
use anyhow::{Context, Result, bail};

use crate::cli::LayoutAction;
use crate::render::columns::{Align, ColumnTable};

pub fn run(action: LayoutAction) -> Result<()> {
    match action {
        LayoutAction::Validate { path, region, zone } => {
            let (region_id, entries) = load_region_layouts(&path, region.as_deref(), zone.as_deref())?;
            let region_def = CATALOG.region(region_id);

            let mut table = ColumnTable::new(
                &[
                    "区域基地",
                    "尺寸",
                    "地面占用",
                    "传送带",
                    "管道",
                    "建筑数",
                    "耗电",
                    "结果",
                ],
                &[
                    Align::Left,
                    Align::Right,
                    Align::Right,
                    Align::Right,
                    Align::Right,
                    Align::Right,
                    Align::Right,
                    Align::Left,
                ],
            );

            let mut total_errors = 0usize;
            let mut details = Vec::new();
            for (base, layout) in &entries {
                let rep = layout_validate(base, layout)?;
                let b_total: u32 = rep.building_counts.values().sum();
                let status = if rep.is_valid() {
                    if rep.warnings.is_empty() {
                        "通过".to_string()
                    } else {
                        format!("通过（{} 告警）", rep.warnings.len())
                    }
                } else {
                    total_errors += rep.errors.len();
                    format!("失败（{} 错误）", rep.errors.len())
                };
                table.add_row(vec![
                    format!("{}（{}）", rep.zone_name, rep.zone),
                    format!("{}×{}", rep.width, rep.height),
                    format!("{:.1}%", rep.occupancy_percent()),
                    format!("{} 格", rep.belt_cells),
                    format!("{} 格", rep.pipe_cells),
                    format!("{b_total} 台"),
                    format!("{}W", rep.power_demand),
                    status,
                ]);
                for e in rep.errors {
                    details.push(format!("  [错误][{}] {e}", rep.zone_name));
                }
                for w in rep.warnings {
                    details.push(format!("  [告警][{}] {w}", rep.zone_name));
                }
            }

            println!("布局静态校验 · 地区：{}（{}）\n", region_def.name, region_id);
            print!("{}", table.render());
            if !details.is_empty() {
                println!("\n【详细诊断】");
                for line in details {
                    println!("{line}");
                }
            }
            if total_errors > 0 {
                bail!("布局静态校验未通过（共 {total_errors} 处错误）");
            }
            Ok(())
        }
    }
}

/// 从单个布局 JSON 文件或地区目录加载一组 `(BaseAreaDef, BaseLayout)`。
pub fn load_region_layouts(
    path: &Path,
    region_override: Option<&str>,
    zone_override: Option<&str>,
) -> Result<(RegionId, Vec<(&'static BaseAreaDef, BaseLayout)>)> {
    if path.is_dir() {
        let region_slug = region_override
            .map(str::to_string)
            .or_else(|| {
                path.file_name()
                    .and_then(|s| s.to_str())
                    .map(str::to_string)
            })
            .context("无法从目录路径推断地区标识，请通过 --region 指定")?;
        let region_id = RegionId::from_slug(&region_slug)
            .with_context(|| format!("未知地区标识：{region_slug}"))?;

        let mut files: Vec<PathBuf> = fs::read_dir(path)
            .with_context(|| format!("无法读取目录：{}", path.display()))?
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
            .collect();
        files.sort();
        if files.is_empty() {
            bail!("目录 {} 中未找到任何 .json 布局文件", path.display());
        }

        // 按内置基地顺序排序，保证多基地输出稳定一致
        let mut loaded = Vec::new();
        for file in files {
            let zone = file
                .file_stem()
                .and_then(|s| s.to_str())
                .context("非法布局文件名")?;
            let base = CATALOG
                .base(region_id, zone)
                .with_context(|| format!("地区 {region_id} 下不存在基地标识：{zone}"))?;
            let layout = BaseLayout::from_file(&file)?;
            loaded.push((base, layout));
        }
        let region_def = CATALOG.region(region_id);
        loaded.sort_by_key(|(b, _)| {
            region_def
                .bases
                .iter()
                .position(|x| x.zone == b.zone)
                .unwrap_or(usize::MAX)
        });
        Ok((region_id, loaded))
    } else {
        let region_slug = region_override
            .map(str::to_string)
            .or_else(|| {
                path.parent()
                    .and_then(|p| p.file_name())
                    .and_then(|s| s.to_str())
                    .map(str::to_string)
            })
            .context("无法从文件路径推断地区标识，请通过 --region 指定")?;
        let region_id = RegionId::from_slug(&region_slug)
            .with_context(|| format!("未知地区标识：{region_slug}"))?;
        let zone = zone_override
            .map(str::to_string)
            .or_else(|| {
                path.file_stem()
                    .and_then(|s| s.to_str())
                    .map(str::to_string)
            })
            .context("无法从文件名推断基地标识，请通过 --zone 指定")?;
        let base = CATALOG
            .base(region_id, &zone)
            .with_context(|| format!("地区 {region_id} 下不存在基地标识：{zone}"))?;
        let layout = BaseLayout::from_file(path)?;
        Ok((region_id, vec![(base, layout)]))
    }
}
