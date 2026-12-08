//! `aic plan` 产线规划子命令薄调度入口。

use aic_planner::plan;
use anyhow::{Result, anyhow};

use crate::cli::PlanArgs;
use crate::config::load_plan_scenario;
use crate::output::emit_text;
use crate::render::tree;

/// 执行 `aic plan` 子命令（读取 TOML 场景配置，求解并输出多列依赖树与配平报告）。
pub fn run(args: PlanArgs) -> Result<()> {
    let request = load_plan_scenario(&args.config)?;
    let result = plan(&request).map_err(|e| anyhow!("{e}"))?;
    let rendered = tree::render_plan_tree(&result, args.ascii);
    emit_text(&rendered, args.out.as_deref(), "规划结果")
}
