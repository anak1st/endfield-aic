//! 布局校验与离散仿真错误类型定义。

use std::path::PathBuf;

use aic_data::{BuildingId, BuildingMode, RegionId};
use thiserror::Error;

/// 布局解析、静态校验或拓扑编译阶段的错误。
#[derive(Debug, Error)]
pub enum SimError {
    /// 读取布局文件失败。
    #[error("无法读取布局文件 {path}：{source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    /// 解析布局 JSON 失败。
    #[error("解析布局文件 {path} 的 JSON 失败：{source}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },

    /// 未知地区标识。
    #[error("未找到地区标识：{0}")]
    UnknownRegion(String),

    /// 地区中不存在指定区域基地。
    #[error("地区 {region} 下不存在区域基地：{zone}")]
    UnknownBase { region: RegionId, zone: String },

    /// 至少需要加载一座基地布局。
    #[error("至少需要提供一座基地布局才能启动仿真")]
    EmptyRegionLayout,

    /// 建筑旋转角非法（仅支持 0/90/180/270）。
    #[error("基地 {zone} 中位于 ({x}, {y}) 的 {building} 旋转角 {rot}° 非法，仅支持 0/90/180/270")]
    InvalidRotation {
        zone: String,
        building: BuildingId,
        x: u16,
        y: u16,
        rot: u16,
    },

    /// 建筑运行模式不受支持。
    #[error("基地 {zone} 中位于 ({x}, {y}) 的 {building} 不支持运行模式 {mode:?}")]
    UnsupportedMode {
        zone: String,
        building: BuildingId,
        x: u16,
        y: u16,
        mode: BuildingMode,
    },

    /// 物流折线非正交或缺少拐点。
    #[error("基地 {zone} 中第 {index} 条{kind}路径非法：{reason}")]
    InvalidPath {
        zone: String,
        kind: &'static str,
        index: usize,
        reason: String,
    },

    /// 静态校验发现阻塞性错误（越界、碰撞或非法暗管配对）。
    #[error("基地 {zone} 静态校验失败（共 {count} 处错误）：{first}")]
    ValidationFailed {
        zone: String,
        count: usize,
        first: String,
    },
}
