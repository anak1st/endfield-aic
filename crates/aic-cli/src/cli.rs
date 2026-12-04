//! 命令行参数与子命令声明（基于 `clap` 派生宏）。

use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "aic", about = "明日方舟：终末地工业区规划与离散仿真命令行工具")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// 查询与导出内置游戏数据（物品、建筑、配方、地区）
    Data {
        #[command(subcommand)]
        action: DataAction,
    },
}

#[derive(Debug, Subcommand)]
pub enum DataAction {
    /// 列出或按关键字检索物品
    Items {
        /// 可选：按 ID 或中文名模糊过滤
        query: Option<String>,
    },
    /// 列出或检索建筑（含尺寸、耗电与端口概要）
    Buildings {
        /// 可选：按 ID 或中文名模糊过滤
        query: Option<String>,
    },
    /// 列出或检索配方
    Recipes {
        /// 可选：按 ID、名称或产物名过滤
        query: Option<String>,
    },
    /// 查看地区预设（资源上限、建筑上限、基地规格）
    Regions,
    /// 将内置游戏数据导出为 Markdown 审查文档（默认输出到 docs/game）
    ExportDocs {
        /// 输出目录路径
        #[arg(long, default_value = "docs/game")]
        out_dir: PathBuf,
    },
}
