//! 命令行参数、子命令枚举与强类型值解析器（基于 `clap` 派生宏）。

use std::path::PathBuf;

use aic_sim::{FullWarehousePolicy, PowerMode};
use clap::{Args, Parser, Subcommand, ValueEnum};

use crate::render::factory_map::{CropRect, PreviewLayer};

/// 命令行根入口。
#[derive(Debug, Parser)]
#[command(
    name = "aic-cli",
    about = "明日方舟：终末地工业区规划、蓝图工具与离散仿真验厂工具"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

/// 顶层子命令集合。
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// 查询内置游戏数据（物品、建筑、配方、地区）
    Data {
        #[command(subcommand)]
        action: DataAction,
    },
    /// 读取 TOML 场景配置，生成多列依赖树与稳态配平报告
    Plan(PlanArgs),
    /// 蓝图插件工具：静态校验、终端预览、生成初始存档与一键验厂（短别名 `bp`）
    #[command(visible_alias = "bp")]
    Blueprint {
        #[command(subcommand)]
        action: BlueprintAction,
    },
    /// 游戏存档与离散仿真引擎：直接围绕地区存档执行校验、预览、状态查看与存档推演
    Sim {
        #[command(subcommand)]
        action: SimAction,
    },
}

/// 蓝图文件、多文件通配符选择器或目录定位参数（供 `blueprint` 各子命令共用）。
#[derive(Debug, Args)]
pub struct BlueprintTargetArgs {
    /// 一个或多个蓝图 JSON 路径、通配符选择器（如 `blueprints/builtin/wuling_*.json`）或目录
    #[arg(required = true)]
    pub paths: Vec<String>,

    /// 可选：显式指定地区标识（单文件/多文件默认从蓝图 `intended` 推断，目录模式需显式指定）
    #[arg(long)]
    pub region: Option<String>,

    /// 可选：显式指定区域标识（仅单文件模式可用，默认从蓝图 `intended` 或文件名推断）
    #[arg(long)]
    pub zone: Option<String>,
}

/// 预览图层命令行枚举参数。
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum LayerArg {
    /// 自动分层：有管道则纵向分出地面层与管道层两张独立图，无管道仅出地面层
    Auto,
    /// 仅显示地面层（建筑与传送带）
    Ground,
    /// 仅突出高架管道层与管道两端涉液/涉气设备
    Pipe,
    /// 供电覆盖视图
    Power,
}

impl From<LayerArg> for PreviewLayer {
    fn from(value: LayerArg) -> Self {
        match value {
            LayerArg::Auto => Self::Auto,
            LayerArg::Ground => Self::Ground,
            LayerArg::Pipe => Self::Pipe,
            LayerArg::Power => Self::Power,
        }
    }
}

/// 满仓边界策略命令行枚举参数。
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum PolicyArg {
    /// 先出仓再入仓
    #[value(name = "out-before-in")]
    OutBeforeIn,
    /// 单拍多轮收敛
    Converge,
    /// 单轮严格扫描
    Strict,
}

impl From<PolicyArg> for FullWarehousePolicy {
    fn from(value: PolicyArg) -> Self {
        match value {
            PolicyArg::OutBeforeIn => Self::OutBeforeIn,
            PolicyArg::Converge => Self::MultiPassConverge,
            PolicyArg::Strict => Self::SinglePassStrict,
        }
    }
}

/// 电力仿真模式命令行枚举参数。
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum PowerModeArg {
    /// 严格电网欠电停机
    Strict,
    /// 无限电力调试
    Infinite,
}

impl From<PowerModeArg> for PowerMode {
    fn from(value: PowerModeArg) -> Self {
        match value {
            PowerModeArg::Strict => Self::Strict,
            PowerModeArg::Infinite => Self::Infinite,
        }
    }
}

/// 静态校验共用输出参数。
#[derive(Debug, Args)]
pub struct CheckCommonArgs {
    /// 可选：将静态校验报告写入指定文件
    #[arg(short, long)]
    pub out: Option<PathBuf>,
}

/// 终端预览共用参数（供 `bp preview` 与 `sim preview` 共用）。
#[derive(Debug, Args)]
pub struct PreviewCommonArgs {
    /// 显示图层
    #[arg(long, value_enum, default_value_t = LayerArg::Auto)]
    pub layer: LayerArg,

    /// 可选：局部放大精细字符预览区域，格式 `x,y,w,h`（例如 `0,0,24,20`）
    #[arg(long, value_parser = parse_crop_rect)]
    pub crop: Option<CropRect>,

    /// 使用纯 ASCII 无彩字符渲染（兼容旧终端或重定向至文本文件）
    #[arg(long, default_value_t = false)]
    pub ascii: bool,

    /// 可选：将预览结果写入指定文件（写文件默认使用无彩纯文本模式）
    #[arg(short, long)]
    pub out: Option<PathBuf>,
}

/// 离散仿真共用参数（供 `bp sim` 与 `sim run` 共用）。
#[derive(Debug, Args)]
pub struct SimRunCommonArgs {
    /// 本次推演时长（支持如 `24h`、`60m`、`3600s` 或纯秒数，默认 `24h`）
    #[arg(long, default_value = "24h", value_parser = parse_duration_secs)]
    pub duration: u64,

    /// 可选：报告稳态检测剔除的预热时长（仅影响报告统计窗口，不影响物理推进或导出存档；
    /// 初始存档默认在总时长大于 1h 时取 `1h` 否则 `0s`，续跑存档默认 `0s`）
    #[arg(long, value_parser = parse_duration_secs)]
    pub warmup: Option<u64>,

    /// 满仓边界策略
    #[arg(long, value_enum, default_value_t = PolicyArg::OutBeforeIn)]
    pub policy: PolicyArg,

    /// 电力仿真模式
    #[arg(long, value_enum, default_value_t = PowerModeArg::Strict)]
    pub power_mode: PowerModeArg,

    /// 可选：将本次推演结束后的完整地区运行态导出为新存档 JSON 文件
    #[arg(long)]
    pub save_out: Option<PathBuf>,

    /// 可选：将仿真验厂报告写入指定文件
    #[arg(short, long)]
    pub out: Option<PathBuf>,
}

/// `aic blueprint` 子命令集合。
#[derive(Debug, Subcommand)]
pub enum BlueprintAction {
    /// 静态校验单个或多个蓝图 JSON 文件（支持通配符选择器或地区目录）
    Check {
        #[command(flatten)]
        target: BlueprintTargetArgs,
        #[command(flatten)]
        common: CheckCommonArgs,
    },
    /// 在终端逐张纵向预览蓝图（含高架管道时默认拆成地面层与管道层两张独立图）
    Preview {
        #[command(flatten)]
        target: BlueprintTargetArgs,
        #[command(flatten)]
        common: PreviewCommonArgs,
    },
    /// 将蓝图落位并导出为初始地区存档 JSON 文件（`tick = 0`）
    #[command(name = "to-save")]
    ToSave {
        #[command(flatten)]
        target: BlueprintTargetArgs,
        /// 输出的地区存档 JSON 文件路径
        #[arg(short, long)]
        out: PathBuf,
    },
    /// 从蓝图初始化存档并运行 2Hz 离散仿真验厂（可选通过 `--save-out` 导出推进后存档）
    Sim {
        #[command(flatten)]
        target: BlueprintTargetArgs,
        #[command(flatten)]
        common: SimRunCommonArgs,
    },
}

/// `aic sim` 子命令集合（纯游戏存档驱动，不依赖蓝图）。
#[derive(Debug, Subcommand)]
pub enum SimAction {
    /// 从地区存档推进 2Hz 离散仿真，输出稳态报告并可选通过 `--save-out` 写出新存档
    Run {
        /// 地区存档 JSON 文件路径
        save: PathBuf,
        #[command(flatten)]
        common: SimRunCommonArgs,
    },
    /// 对地区存档中的全部基地执行静态校验
    Check {
        /// 地区存档 JSON 文件路径
        save: PathBuf,
        #[command(flatten)]
        common: CheckCommonArgs,
    },
    /// 在终端逐张纵向预览地区存档中的基地布局
    Preview {
        /// 地区存档 JSON 文件路径
        save: PathBuf,
        #[command(flatten)]
        common: PreviewCommonArgs,
    },
    /// 查看地区存档的当前运行时刻、基地概览与共享总仓库存
    Info {
        /// 地区存档 JSON 文件路径
        save: PathBuf,
        /// 可选：将存档概览写入指定文件
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
}

/// `aic data` 子命令集合。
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
    /// 导出静态目录（按类别拆分为多个 JSON 文件，确定性输出）
    Export {
        /// 输出目录
        #[arg(short, long)]
        out: PathBuf,
        /// 只校验目录内文件是否与当前数据一致，不写入（不一致时以非零码退出）
        #[arg(long, default_value_t = false)]
        check: bool,
    },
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

/// 解析时长参数字符串（支持 `24h`、`60m`、`3600s` 或纯秒数）。
pub fn parse_duration_secs(raw: &str) -> Result<u64, String> {
    let s = raw.trim();
    if let Some(m) = s.strip_suffix('m') {
        let v: u64 = m.parse().map_err(|_| format!("非法时长：{raw}"))?;
        v.checked_mul(60)
            .ok_or_else(|| format!("时长数值溢出：{raw}"))
    } else if let Some(h) = s.strip_suffix('h') {
        let v: u64 = h.parse().map_err(|_| format!("非法时长：{raw}"))?;
        v.checked_mul(3600)
            .ok_or_else(|| format!("时长数值溢出：{raw}"))
    } else if let Some(sec) = s.strip_suffix('s') {
        sec.parse().map_err(|_| format!("非法时长：{raw}"))
    } else {
        s.parse().map_err(|_| format!("非法时长：{raw}"))
    }
}

/// 解析 `x,y,w,h` 格式的局部裁切区域参数。
pub fn parse_crop_rect(raw: &str) -> Result<CropRect, String> {
    let parts: Vec<&str> = raw.split(',').map(str::trim).collect();
    if parts.len() != 4 {
        return Err(format!(
            "非法裁切区域：{raw}（格式应为 x,y,w,h，如 0,0,24,20）"
        ));
    }
    let parse_u16 = |s: &str| {
        s.parse::<u16>()
            .map_err(|_| format!("非法坐标或尺寸数值：{s}"))
    };
    let x = parse_u16(parts[0])?;
    let y = parse_u16(parts[1])?;
    let width = parse_u16(parts[2])?;
    let height = parse_u16(parts[3])?;
    if width == 0 || height == 0 {
        return Err("裁切窗口的宽度与高度必须大于 0".to_string());
    }
    Ok(CropRect {
        x,
        y,
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 校验时长字符串解析支持小时、分钟、秒与纯秒数，并拦截非法格式。
    #[test]
    fn parse_duration_secs_handles_units_and_rejects_invalid() {
        assert_eq!(parse_duration_secs("24h").unwrap(), 86_400);
        assert_eq!(parse_duration_secs("30m").unwrap(), 1_800);
        assert_eq!(parse_duration_secs("45s").unwrap(), 45);
        assert_eq!(parse_duration_secs("120").unwrap(), 120);
        assert!(parse_duration_secs("10d").is_err());
        assert!(parse_duration_secs("abc").is_err());
    }

    /// 校验裁切区域解析对合法矩形及零宽高、缺段异常的处理。
    #[test]
    fn parse_crop_rect_validates_format_and_dimensions() {
        assert_eq!(
            parse_crop_rect("4, 8, 20, 16").unwrap(),
            CropRect {
                x: 4,
                y: 8,
                width: 20,
                height: 16
            }
        );
        assert!(parse_crop_rect("0,0,0,10").is_err());
        assert!(parse_crop_rect("0,0,10").is_err());
    }
}
