//! `aic-cli` 命令行程序入口。
//!
//! 负责初始化结构化日志（`tracing`）、解析 `clap` 命令行参数并分发到对应子命令；
//! 所有核心求解、蓝图操作与离散仿真逻辑均下沉至底层库 crate，本入口仅做薄调度。

mod cli;
mod commands;
mod config;
mod output;
mod render;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::EnvFilter;

use crate::cli::{Cli, Commands};

fn main() -> Result<()> {
    // 默认仅输出警告及以上日志，可通过环境变量 RUST_LOG=debug 开启详细追踪。
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")),
        )
        .init();

    let cli = Cli::parse();
    match cli.command {
        Commands::Data { action } => commands::data::run(action),
        Commands::Plan(args) => commands::plan::run(args),
        Commands::Blueprint { action } => commands::blueprint::run(action),
        Commands::Sim { action } => commands::sim::dispatch(action),
    }
}
