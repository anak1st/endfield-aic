//! 纯内部 ID 的声明式基地布局数据结构与校验报告定义。

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use aic_data::{BuildingId, BuildingMode, Direction, ItemId, ProjectionKind};
use serde::{Deserialize, Serialize};

use crate::error::SimError;

/// 序列化辅助判定：字段为 `0` 时跳过输出以保持布局 JSON 紧凑。
fn is_zero_u16(v: &u16) -> bool {
    *v == 0
}

/// 序列化辅助判定：布尔字段为 `false` 时跳过输出以保持布局 JSON 紧凑。
fn is_false(v: &bool) -> bool {
    !*v
}

/// 单座工业基地的声明式布局文件结构（`layouts/<region>/<zone>.json`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BaseLayout {
    /// 建筑与 1×1 物流功能件（统一使用内部 `BuildingId`）。
    pub buildings: Vec<BuildingPlacement>,
    /// 地面层传送带折线路径。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub belts: Vec<PathSegment>,
    /// 高架层管道折线路径。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pipes: Vec<PathSegment>,
    /// 基地内部暗管配对列表：`[暗管入口坐标, 暗管出口坐标]`。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conduits: Vec<[[u16; 2]; 2]>,
    /// 冷启动阶段预置于地区共享总仓的初始库存（完全由布局或场景配置显式声明）。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub initial_warehouse: BTreeMap<ItemId, u64>,
}

impl BaseLayout {
    /// 从 JSON 字符串解析基地布局。
    pub fn from_json_str(content: &str, path_hint: &Path) -> Result<Self, SimError> {
        serde_json::from_str(content).map_err(|source| SimError::Json {
            path: path_hint.to_path_buf(),
            source,
        })
    }

    /// 从磁盘文件读取并解析基地布局 JSON。
    pub fn from_file(path: &Path) -> Result<Self, SimError> {
        let content = fs::read_to_string(path).map_err(|source| SimError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_json_str(&content, path)
    }
}

/// 单个建筑或 1×1 物流功能件的摆放实例。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildingPlacement {
    /// 建筑内部强类型标识。
    pub kind: BuildingId,
    /// 左上角网格坐标 `[x, y]`。
    pub pos: [u16; 2],
    /// 顺时针旋转角（`0` / `90` / `180` / `270`，默认 `0`）。
    #[serde(default, skip_serializing_if = "is_zero_u16")]
    pub rot: u16,
    /// 运行模式（为设备默认模式时省略）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<BuildingMode>,
    /// 物品配置（取货口出货物品，或准入口过滤物品）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<ItemId>,
    /// 限流速率（个/分钟，仅准入口有效）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<u32>,
    /// 定量通行上限（累计放行满该数量后自动关阀，仅物品准入口有效）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// 手动关闭开关（仅支持开关的设备有效：`true` 表示停机且不耗电，默认开启）。
    #[serde(default, skip_serializing_if = "is_false")]
    pub disabled: bool,
    /// 仓储模式开关（仅协议储存箱有效：关闭无线传输，默认无线传输模式）。
    #[serde(default, skip_serializing_if = "is_false")]
    pub storage_mode: bool,
    /// 手动预装于该设备内部缓存的启动物料。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub initial_items: BTreeMap<ItemId, u32>,
    /// 明晦投影相位配置（单侧投影 1 项，双侧投影 `[东侧, 南侧]` 2 项）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub projections: Vec<ProjectionKind>,
    /// 输出阻塞时自动清理缓存开关（兼容保留；以建筑原型阻塞通道阈值为准）。
    #[serde(default, skip_serializing_if = "is_false")]
    pub auto_clear: bool,
    /// 反应池多产物输出口物品过滤配置。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outputs: Option<ReactorOutputs>,
    /// 外部边界流体/气体供料声明（未配对暗管出口或边界准入口）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<ItemId>,
    /// 外部边界排污/泄洪声明（未配对暗管入口）。
    #[serde(default, skip_serializing_if = "is_false")]
    pub sink: bool,
}

/// 反应池多产物输出口过滤配置。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReactorOutputs {
    /// 第一路流体输出口（`PortTag::FluidA`）指定产物。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fluid_a: Option<ItemId>,
    /// 第二路流体输出口（`PortTag::FluidB`）指定产物。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fluid_b: Option<ItemId>,
    /// 固体输出口（`PortTag::Solid`）指定产物。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solid: Option<ItemId>,
}

/// 传送带或管道的正交折线段。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathSegment {
    /// 起点格接收上游来料的方向。
    #[serde(rename = "in")]
    pub dir_in: Direction,
    /// 终点格向下游出料的方向。
    #[serde(rename = "out")]
    pub dir_out: Direction,
    /// 正交折线拐点序列（单格可仅含 1 个点）。
    pub pts: Vec<[u16; 2]>,
}

/// 单座基地静态校验结果。
#[derive(Debug, Clone, Serialize)]
pub struct ValidationReport {
    /// 基地所属地区标识字符串。
    pub region: String,
    /// 区域标识。
    pub zone: String,
    /// 区域中文名。
    pub zone_name: String,
    /// 建设点中文名。
    pub base_name: String,
    /// 基地网格宽度。
    pub width: u16,
    /// 基地网格高度。
    pub height: u16,
    /// 地面层占用格数（含设备与传送带）。
    pub ground_occupied_cells: usize,
    /// 基地总格数。
    pub total_cells: usize,
    /// 传送带总格数。
    pub belt_cells: usize,
    /// 管道总格数。
    pub pipe_cells: usize,
    /// 按建筑类型汇总的实建台数（BOM）。
    pub building_counts: BTreeMap<BuildingId, u32>,
    /// 基地设备额定总耗电（不含发电）。
    pub power_demand: u32,
    /// 阻塞性静态错误列表。
    pub errors: Vec<String>,
    /// 非阻塞告警列表。
    pub warnings: Vec<String>,
}

impl ValidationReport {
    /// 地面空间利用率（百分比 `0.0..=100.0`）。
    pub fn occupancy_percent(&self) -> f64 {
        if self.total_cells == 0 {
            0.0
        } else {
            self.ground_occupied_cells as f64 * 100.0 / self.total_cells as f64
        }
    }

    /// 校验是否无阻塞性错误。
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}
