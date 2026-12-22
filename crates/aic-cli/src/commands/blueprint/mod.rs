//! `aic blueprint`（短别名 `bp`）蓝图插件子命令薄调度模块。
//!
//! 职责边界：通过 `aic-blueprint` 按蓝图内部声明的 `requirements.intended` 分地区加载并装配为 `RegionSave`，
//! 校验、终端预览与 2Hz 离散仿真统一支持单地区或多地区连续执行。

mod glob;

use aic_blueprint::load_blueprints_by_region;
use aic_data::CATALOG;
use aic_sim::RegionSave;
use anyhow::{Result, bail};

use crate::cli::{BlueprintAction, BlueprintTargetArgs};
use crate::commands::sim;
use glob::expand_cli_paths;

/// 对多份地区存档逐一执行操作，所有地区均处理并呈现后再统一汇总失败。
fn run_across_regions(
    saves: &[RegionSave],
    action_label: &str,
    mut f: impl FnMut(&RegionSave) -> Result<()>,
) -> Result<()> {
    let mut failures = Vec::new();
    for save in saves {
        if let Err(err) = f(save) {
            let region_name = CATALOG.region(save.region).name;
            failures.push(format!("{region_name}（{}）：{err}", save.region));
        }
    }
    if failures.is_empty() {
        return Ok(());
    }
    if saves.len() == 1 {
        bail!("{}", failures[0]);
    }
    bail!(
        "共 {} 个地区未通过{action_label}：\n  - {}",
        failures.len(),
        failures.join("\n  - ")
    );
}

/// 调度执行 `aic blueprint` 子命令。
pub fn run(action: BlueprintAction) -> Result<()> {
    match action {
        BlueprintAction::Check { target, common } => {
            let saves = load_blueprints_as_saves(&target)?;
            if saves.len() > 1 && common.out.is_some() {
                bail!(
                    "多地区蓝图同时校验不支持写入单一 --out 文件，请按单地区选择或直接输出至终端"
                );
            }
            run_across_regions(&saves, "蓝图静态校验", |save| {
                sim::check::run_on_save(save, "蓝图静态校验", &common)
            })
        }
        BlueprintAction::Preview { target, common } => {
            let saves = load_blueprints_as_saves(&target)?;
            if saves.len() > 1 && common.out.is_some() {
                bail!(
                    "多地区蓝图同时预览不支持写入单一 --out 文件，请按单地区选择或直接输出至终端"
                );
            }
            run_across_regions(&saves, "蓝图终端预览", |save| {
                sim::preview::run_on_save(save, "蓝图终端预览", &common)
            })
        }
        BlueprintAction::ToSave { target, out } => {
            let saves = load_blueprints_as_saves(&target)?;
            if saves.len() != 1 {
                bail!(
                    "to-save 导出单份地区存档文件仅支持单个地区，当前匹配到 {} 个地区，请按单地区蓝图筛选",
                    saves.len()
                );
            }
            let save = &saves[0];
            save.save_to_file(&out)?;
            println!(
                "已由蓝图生成初始地区存档（{} 座基地）：{}",
                save.bases.len(),
                out.display()
            );
            Ok(())
        }
        BlueprintAction::Sim { target, common } => {
            let saves = load_blueprints_as_saves(&target)?;
            if saves.len() > 1 && (common.save_out.is_some() || common.out.is_some()) {
                bail!(
                    "多地区联合仿真不支持写入单一 --save-out / --out 文件，请按单地区选择或直接输出至终端"
                );
            }
            run_across_regions(&saves, "多地区蓝图仿真", |save| {
                sim::run::run_on_save(save, &common)
            })
        }
    }
}

/// 加载一个或多个蓝图文件、通配符选择器或目录，并按 `requirements.intended` 装配为有序地区存档列表。
fn load_blueprints_as_saves(target: &BlueprintTargetArgs) -> Result<Vec<RegionSave>> {
    let expanded = expand_cli_paths(&target.paths)?;
    let regions = load_blueprints_by_region(&expanded)?;
    regions
        .into_iter()
        .map(|loaded| Ok(loaded.to_save()?))
        .collect()
}
