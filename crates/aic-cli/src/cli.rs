//! 命令行参数与子命令声明（基于 `clap` 派生宏）。

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(name = "aic", about = "明日方舟：终末地工业区规划与离散仿真命令行工具")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// 查询内置游戏数据（物品、建筑、配方、地区）
    Data {
        #[command(subcommand)]
        action: DataAction,
    },
    /// 静态产线规划、多列依赖树分析与设备/资源配平
    Plan(PlanArgs),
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
}

/// `aic plan` 输出格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum PlanFormat {
    /// 无框线多列对齐依赖树 + 汇总表（默认）
    Tree,
    /// 紧凑汇总表（配方明细、设备 BOM、源头资源与告警）
    Table,
    /// 完整结构化 JSON（供仿真对照或二次处理）
    Json,
    /// Mermaid flowchart LR 流程图
    Mermaid,
    /// Graphviz DOT 依赖图
    Dot,
}

/// `aic plan` 子命令参数。
#[derive(Debug, Args)]
pub struct PlanArgs {
    /// 目标工业地区（默认 wuling；可选 valley_iv / 四号谷地、wuling / 武陵）
    #[arg(short, long)]
    pub region: Option<String>,

    /// 目标产物与速率，格式 `物品:每分钟速率`，支持逗号分隔或重复传入
    #[arg(short, long)]
    pub target: Vec<String>,

    /// 中间或共享产物的稳态总产速控制，格式 `物品:每分钟总产速`，支持逗号分隔或重复传入
    #[arg(short, long)]
    pub produce: Vec<String>,

    /// 自定义配方优先级覆写，格式 `物品=配方1,配方2`（顺序由高到低），可重复传入
    #[arg(long)]
    pub recipe: Vec<String>,

    /// 禁用指定配方（支持 ID 或中文名，逗号分隔或重复传入）
    #[arg(long)]
    pub disable_recipe: Vec<String>,

    /// 将指定物品视为外部库存直供，不再向上展开生产链
    #[arg(long)]
    pub external: Vec<String>,

    /// 忽略地区建筑数量上限
    #[arg(long, default_value_t = false)]
    pub no_building_limits: bool,

    /// 从 TOML 场景配置文件加载规划请求（命令行参数可覆盖其中选项）
    #[arg(short, long)]
    pub config: Option<PathBuf>,

    /// 输出格式（tree | table | json | mermaid | dot）
    #[arg(short, long, value_enum, default_value_t = PlanFormat::Tree)]
    pub format: PlanFormat,

    /// 依赖树改用纯 ASCII 线条连接符（兼容老旧终端字体）
    #[arg(long, default_value_t = false)]
    pub ascii: bool,

    /// 可选：将规划结果写入指定文件路径
    #[arg(short, long)]
    pub out: Option<PathBuf>,
}
