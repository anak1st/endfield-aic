//! 基地工厂校验与离散仿真错误类型定义。

use std::path::PathBuf;

use aic_data::{BuildingId, BuildingMode, RegionId};
use thiserror::Error;

/// 基地工厂解析、静态校验或拓扑编译阶段的错误。
#[derive(Debug, Error)]
pub enum SimError {
    /// 读取基地存档文件失败。
    #[error("无法读取基地存档文件 {path}：{source}")]
    Io {
        /// 发生错误的文件路径。
        path: PathBuf,
        /// 底层文件系统 I/O 错误。
        #[source]
        source: std::io::Error,
    },

    /// 解析基地存档 JSON 失败。
    #[error("解析基地存档文件 {path} 的 JSON 失败：{source}")]
    Json {
        /// 发生解析错误的文件路径。
        path: PathBuf,
        /// 底层 JSON 解析错误。
        #[source]
        source: serde_json::Error,
    },

    /// 存档格式版本不受当前引擎支持。
    #[error("存档文件 {path} 的格式版本 {found} 不受支持（当前仅支持版本 1..={supported}）")]
    UnsupportedSaveVersion {
        /// 发生错误的文件路径。
        path: PathBuf,
        /// 文件中声明的格式版本号。
        found: u32,
        /// 当前引擎支持的最高版本号。
        supported: u32,
    },

    /// 未知地区标识。
    #[error("未找到地区标识：{0}")]
    UnknownRegion(String),

    /// 地区中不存在指定区域基地。
    #[error("地区 {region} 下不存在区域基地：{zone}")]
    UnknownBase {
        /// 查询的地区标识。
        region: RegionId,
        /// 未匹配到的基地所在区域标识。
        zone: String,
    },

    /// 至少需要加载一座基地工厂。
    #[error("至少需要提供一座基地工厂才能启动仿真")]
    EmptyRegionFactory,

    /// 建筑旋转角非法（仅支持 0/90/180/270）。
    #[error("基地 {zone} 中位于 ({x}, {y}) 的 {building} 旋转角 {rot}° 非法，仅支持 0/90/180/270")]
    InvalidRotation {
        /// 所属基地的区域标识。
        zone: String,
        /// 发生错误的建筑标识。
        building: BuildingId,
        /// 建筑左上角 X 坐标。
        x: u16,
        /// 建筑左上角 Y 坐标。
        y: u16,
        /// 非法的旋转角度值。
        rot: u16,
    },

    /// 建筑运行模式不受支持。
    #[error("基地 {zone} 中位于 ({x}, {y}) 的 {building} 不支持运行模式 {mode:?}")]
    UnsupportedMode {
        /// 所属基地的区域标识。
        zone: String,
        /// 发生错误的建筑标识。
        building: BuildingId,
        /// 建筑左上角 X 坐标。
        x: u16,
        /// 建筑左上角 Y 坐标。
        y: u16,
        /// 建筑实例中指定的非法运行模式。
        mode: BuildingMode,
    },

    /// 常规生产设备的运行模式缺少槽位布局声明。
    #[error("建筑 {building:?} 的运行模式 {mode:?} 缺少槽位布局声明")]
    MissingMachineSlotLayout {
        /// 缺少槽位布局的建筑标识。
        building: BuildingId,
        /// 缺少槽位布局的运行模式。
        mode: BuildingMode,
    },

    /// 物流折线非正交或缺少拐点。
    #[error("基地 {zone} 中第 {index} 条{kind}路径非法：{reason}")]
    InvalidPath {
        /// 所属基地的区域标识。
        zone: String,
        /// 路径中文类别名（传送带或管道）。
        kind: &'static str,
        /// 该路径在数组中的序号（从 0 开始）。
        index: usize,
        /// 具体非法原因描述。
        reason: String,
    },

    /// 静态校验发现阻塞性错误（越界、碰撞或非法暗管配对）。
    #[error("基地 {zone} 静态校验失败（共 {count} 处错误）：{first}")]
    ValidationFailed {
        /// 所属基地的区域标识。
        zone: String,
        /// 检测到的阻塞性错误总数。
        count: usize,
        /// 首条阻塞性错误详情。
        first: String,
    },
}
