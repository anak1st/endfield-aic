//! `aic blueprint`（短别名 `bp`）子命令路由模块。
//!
//! 职责拆分：
//! - `check`：蓝图落位静态校验与空间汇总；
//! - `preview`：逐张纵向终端蓝图预览（含高架管道时默认分出地面与管道两张图）；
//! - `sim`：将蓝图落位至基地实景后调用 `aic-sim` 内核执行 2Hz 离散仿真验厂。

mod check;
mod preview;
mod sim;

use anyhow::Result;

use crate::cli::BlueprintAction;

/// 调度执行 `aic blueprint` 子命令。
pub fn run(action: BlueprintAction) -> Result<()> {
    match action {
        BlueprintAction::Check(target) => check::run(&target),
        BlueprintAction::Preview(args) => preview::run(&args),
        BlueprintAction::Sim(args) => sim::run(args),
    }
}
