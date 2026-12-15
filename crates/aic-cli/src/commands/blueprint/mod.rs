//! `aic blueprint`（短别名 `bp`）蓝图插件子命令薄调度模块。
//!
//! 职责边界：仅负责通过 `aic-blueprint` 读取蓝图并落位装配为初始地区存档（`RegionSave`），
//! 后续的校验、终端预览与 2Hz 离散仿真全部委托给 `commands::sim` 统一存档流水线执行。

use aic_blueprint::load_region_blueprints_from_specs;
use aic_sim::RegionSave;
use anyhow::Result;

use crate::cli::{BlueprintAction, BlueprintTargetArgs};
use crate::commands::sim;

/// 调度执行 `aic blueprint` 子命令。
pub fn run(action: BlueprintAction) -> Result<()> {
    match action {
        BlueprintAction::Check { target, common } => {
            let save = load_blueprint_as_save(&target)?;
            sim::check::run_on_save(&save, "蓝图静态校验", &common)
        }
        BlueprintAction::Preview { target, common } => {
            let save = load_blueprint_as_save(&target)?;
            sim::preview::run_on_save(&save, "蓝图终端预览", &common)
        }
        BlueprintAction::ToSave { target, out } => {
            let save = load_blueprint_as_save(&target)?;
            save.save_to_file(&out)?;
            println!(
                "已由蓝图生成初始地区存档（{} 座基地）：{}",
                save.bases.len(),
                out.display()
            );
            Ok(())
        }
        BlueprintAction::Sim { target, common } => {
            let save = load_blueprint_as_save(&target)?;
            sim::run::run_on_save(&save, &common)
        }
    }
}

/// 加载一个或多个蓝图文件、通配符选择器或目录，并将其原位落位装配为初始地区存档。
fn load_blueprint_as_save(target: &BlueprintTargetArgs) -> Result<RegionSave> {
    let loaded = load_region_blueprints_from_specs(
        &target.paths,
        target.region.as_deref(),
        target.zone.as_deref(),
    )?;
    Ok(loaded.to_save()?)
}
