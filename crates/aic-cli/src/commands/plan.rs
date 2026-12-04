//! `aic plan` 产线规划子命令实现。

use std::fs;

use aic_planner::plan;
use anyhow::{Context, Result, anyhow};

use crate::cli::PlanArgs;
use crate::config::load_plan_scenario;
use crate::render::tree;

/// 执行 `aic plan` 子命令（统一读取 TOML 场景配置，渲染依赖树与汇总报表）。
pub fn run(args: PlanArgs) -> Result<()> {
    let request = load_plan_scenario(&args.config)?;
    let result = plan(&request).map_err(|e| anyhow!("{e}"))?;
    let rendered = tree::render_plan_tree(&result, args.ascii);

    if let Some(ref out_path) = args.out {
        fs::write(out_path, &rendered)
            .with_context(|| format!("写入输出文件失败：{}", out_path.display()))?;
        println!("已导出规划结果至：{}", out_path.display());
    } else {
        print!("{rendered}");
    }

    Ok(())
}
