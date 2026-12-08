//! `aic sim` 子命令路由与统一地区存档执行流水线。
//!
//! 本模块直接面向 `aic_sim::RegionSave` 工作，不依赖蓝图插件；
//! 同时向 `commands::blueprint` 开放 `check` / `preview` / `run` 复用入口，保证蓝图与存档共享同一套核心流水线。

pub mod check;
pub mod info;
pub mod preview;
pub mod run;

use aic_sim::RegionSave;
use anyhow::Result;

use crate::cli::SimAction;

/// 调度执行 `aic sim` 子命令。
pub fn dispatch(action: SimAction) -> Result<()> {
    match action {
        SimAction::Run { save, common } => {
            let loaded = RegionSave::from_file(&save)?;
            run::run_on_save(&loaded, &common)
        }
        SimAction::Check { save, common } => {
            let loaded = RegionSave::from_file(&save)?;
            check::run_on_save(&loaded, "存档静态校验", &common)
        }
        SimAction::Preview { save, common } => {
            let loaded = RegionSave::from_file(&save)?;
            preview::run_on_save(&loaded, "存档终端预览", &common)
        }
        SimAction::Info { save, out } => {
            let loaded = RegionSave::from_file(&save)?;
            info::run_on_save(&loaded, out.as_deref())
        }
    }
}
