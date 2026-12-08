//! 命令行参数与子命令声明（基于 `clap` 派生宏）。

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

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
    /// 读取 TOML 场景配置，生成多列依赖树与稳态配平报告
    Plan(PlanArgs),
    /// 蓝图工具集（静态校验等，短别名 `bp`）
    #[command(visible_alias = "bp")]
    Blueprint {
        #[command(subcommand)]
        action: BlueprintAction,
    },
    /// 运行 2Hz 多基地离散仿真并输出稳态验厂报告
    Sim(SimArgs),
}

/// 蓝图文件或地区蓝图目录定位参数（供蓝图与仿真子命令共用）。
#[derive(Debug, Args)]
pub struct BlueprintTargetArgs {
    /// 蓝图 JSON 文件或地区蓝图目录路径（如 blueprints/wuling）
    pub path: PathBuf,

    /// 可选：显式指定地区标识（默认从目录或父目录名推断）
    #[arg(long)]
    pub region: Option<String>,

    /// 可选：显式指定区域标识（单文件模式默认从文件名推断）
    #[arg(long)]
    pub zone: Option<String>,
}

/// `aic blueprint` 子命令集合。
#[derive(Debug, Subcommand)]
pub enum BlueprintAction {
    /// 静态校验单个蓝图 JSON 文件或整个地区蓝图目录
    Check(BlueprintTargetArgs),
}

/// `aic sim` 子命令参数。
#[derive(Debug, Args)]
pub struct SimArgs {
    #[command(flatten)]
    pub target: BlueprintTargetArgs,

    /// 总仿真时长（支持如 `24h`、`60m`、`3600s` 或纯秒数，默认 `24h`）
    #[arg(long, default_value = "24h")]
    pub duration: String,

    /// 预热时长（稳态速率仅统计预热之后窗口，默认 `1h`）
    #[arg(long, default_value = "1h")]
    pub warmup: String,

    /// 满仓边界策略：`out-before-in`（先出后进）| `converge`（多轮收敛）| `strict`（单轮严格）
    #[arg(long, default_value = "out-before-in")]
    pub policy: String,

    /// 电力仿真模式（strict：严格电网欠电停机 | infinite：无限电力调试）
    #[arg(long, default_value = "strict")]
    pub power_mode: String,

    /// 可选：将仿真报告写入指定文件
    #[arg(short, long)]
    pub out: Option<PathBuf>,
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

/// `aic plan` 子命令参数。
#[derive(Debug, Args)]
pub struct PlanArgs {
    /// TOML 场景配置文件路径（如 plans/wuling_graduation.toml）
    pub config: PathBuf,

    /// 依赖树改用纯 ASCII 线条连接符（兼容老旧终端字体）
    #[arg(long, default_value_t = false)]
    pub ascii: bool,

    /// 可选：将规划结果写入指定文件路径
    #[arg(short, long)]
    pub out: Option<PathBuf>,
}
