//! 蓝图加载、编解码与几何操作错误类型定义。

use std::path::PathBuf;

use aic_data::{BuildingId, RegionId};
use thiserror::Error;

/// 蓝图解析、目录发现或几何变换错误。
#[derive(Debug, Error)]
pub enum BlueprintError {
    /// 读取或写入蓝图文件失败。
    #[error("读写蓝图文件 {path} 失败：{source}")]
    Io {
        /// 发生错误的文件路径。
        path: PathBuf,
        /// 底层文件系统错误。
        #[source]
        source: std::io::Error,
    },

    /// 解析或序列化蓝图 JSON 失败。
    #[error("处理蓝图文件 {path} 的 JSON 失败：{source}")]
    Json {
        /// 发生错误的文件路径。
        path: PathBuf,
        /// 底层 JSON 错误。
        #[source]
        source: serde_json::Error,
    },

    /// 无法从路径推断地区标识。
    #[error("无法从路径 {0} 推断地区标识，请通过 --region 显式指定")]
    CannotInferRegion(PathBuf),

    /// 无法从文件名推断基地标识。
    #[error("无法从文件 {0} 推断基地标识，请通过 --zone 显式指定")]
    CannotInferZone(PathBuf),

    /// 未知地区标识。
    #[error("未知地区标识：{0}")]
    UnknownRegion(String),

    /// 地区中不存在指定区域基地。
    #[error("地区 {region} 下不存在基地标识：{zone}")]
    UnknownBase {
        /// 地区标识。
        region: RegionId,
        /// 未匹配到的区域标识。
        zone: String,
    },

    /// 目录中不存在任何蓝图 JSON 文件。
    #[error("目录 {0} 中未找到任何 .json 蓝图文件")]
    EmptyDirectory(PathBuf),

    /// 非法旋转角度（仅允许 0 / 90 / 180 / 270）。
    #[error("蓝图旋转角 {0}° 非法，仅支持 0/90/180/270")]
    InvalidRotation(u16),

    /// 平移落位导致坐标超出 `u16` 上界。
    #[error("蓝图落位偏移 ({x}, {y}) 导致网格坐标溢出")]
    CoordinateOverflow {
        /// 落位偏移 X。
        x: u16,
        /// 落位偏移 Y。
        y: u16,
    },

    /// 建筑缺少稳定 id。
    #[error("蓝图建筑缺少 id")]
    EmptyBuildingId,

    /// 建筑 id 在蓝图内重复。
    #[error("蓝图建筑 id 重复：{0}")]
    DuplicateBuildingId(String),

    /// 暗管或启动要求引用了不存在的建筑 id。
    #[error("蓝图引用了不存在的建筑 id：{0}")]
    DanglingReference(String),

    /// `info.icon` 引用了目录中不存在的设备或物品。
    #[error("蓝图图标引用了不存在的设备或物品")]
    UnknownIcon,

    /// 不可由蓝图建造的核心设施出现在 `placement.buildings` 中。
    #[error("不可建造的核心设施 {0:?} 不应出现在 placement.buildings，应写入 requirements.core")]
    NonBuildableInPlacement(BuildingId),

    /// `requirements.core` 中的协议核心建议配置不合法。
    #[error("蓝图建议协议核心配置非法：{0}")]
    InvalidCoreRequirement(String),

    /// 目录加载时同地区同基地匹配到多份冲突蓝图文件。
    #[error("地区 {region} 基地 {zone} 存在多份重复蓝图：{first} 与 {second}")]
    DuplicateZoneBlueprint {
        /// 地区标识。
        region: RegionId,
        /// 冲突基地标识。
        zone: String,
        /// 先加载的蓝图文件路径。
        first: PathBuf,
        /// 后加载的冲突蓝图文件路径。
        second: PathBuf,
    },

    /// 从基地提取蓝图时包含多台协议核心，无法唯一归入 `requirements.core`。
    #[error("提取蓝图时检测到 {count} 台协议核心，单张蓝图最多允许包含 1 台协议核心")]
    MultipleProtocolCores {
        /// 检测到的协议核心台数。
        count: usize,
    },

    /// 路径或通配符选择器未匹配到任何蓝图文件。
    #[error("未匹配到任何蓝图文件：{0}")]
    NoMatchingBlueprints(String),

    /// 多文件输入中混入了不同地区的蓝图。
    #[error("蓝图文件 {path} 属于地区 {found}，与目标地区 {expected} 不一致")]
    MixedRegions {
        /// 期望的目标地区。
        expected: RegionId,
        /// 冲突文件所属的地区。
        found: RegionId,
        /// 冲突的蓝图文件路径。
        path: PathBuf,
    },

    /// 同时传入多份蓝图文件时不允许用 `--zone` 统一覆写基地标识。
    #[error("同时加载多份蓝图文件时不能使用 --zone 统一覆写基地标识")]
    ZoneOverrideOnMultipleFiles,
}
