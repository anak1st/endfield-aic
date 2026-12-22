//! 单座基地实体工厂数据结构与静态校验报告定义。

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use aic_data::{BuildingId, BuildingMode, Direction, FormationPolarity, ItemId};
use serde::{Deserialize, Serialize};

use crate::error::SimError;
use crate::primitives::{is_false, is_zero_u16};

/// 单座工业基地的实体建设状态（可由手摆编辑，也可由蓝图插件粘贴落位生成）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BaseFactory {
    /// 基地内已摆放的建筑与 1×1 物流功能件（统一使用内部 `BuildingId`）。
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
    /// 冷启动阶段预置于地区共享总仓的初始库存（完全由实景存档或运行选项显式声明）。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub initial_warehouse: BTreeMap<ItemId, u64>,
}

impl BaseFactory {
    /// 从 JSON 字符串解析基地实体存档。
    pub fn from_json_str(content: &str, path_hint: &Path) -> Result<Self, SimError> {
        serde_json::from_str(content).map_err(|source| SimError::Json {
            path: path_hint.to_path_buf(),
            source,
        })
    }

    /// 从磁盘文件读取并解析基地实体存档 JSON。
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
    /// 明晦炉阵列区明/晦极性配置（单侧 1 项，双侧 `[东侧, 南侧]` 2 项）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub formations: Vec<FormationPolarity>,
    /// 复数配方输出阻塞自动清槽开关（仅支持该机制的反应池有效，默认关闭）。
    #[serde(default, skip_serializing_if = "is_false")]
    pub auto_clear: bool,
    /// 多路输出口选品配置（键须匹配建筑端口声明的 `slot` 名称）。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub outputs: BTreeMap<String, ItemId>,
    /// 外部边界流体/气体供料声明（未配对暗管出口或边界准入口）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<ItemId>,
    /// 外部边界排污/泄洪声明（未配对暗管入口）。
    #[serde(default, skip_serializing_if = "is_false")]
    pub sink: bool,
}

impl BuildingPlacement {
    /// 以默认配置在指定坐标构造一个建筑摆放实例（旋转 0°、无额外开关与预装物料）。
    pub fn new(kind: BuildingId, pos: [u16; 2]) -> Self {
        Self {
            kind,
            pos,
            rot: 0,
            mode: None,
            item: None,
            rate: None,
            limit: None,
            disabled: false,
            storage_mode: false,
            initial_items: BTreeMap::new(),
            formations: Vec::new(),
            auto_clear: false,
            outputs: BTreeMap::new(),
            source: None,
            sink: false,
        }
    }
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

/// 校验问题的严重级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueSeverity {
    /// 阻塞性错误，存在时基地不可运行。
    Error,
    /// 非阻塞告警，仅提示可能不符合预期。
    Warning,
}

/// 校验问题的类别，供前端按类型着色或筛选。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueCode {
    /// 越出基地边界。
    Boundary,
    /// 同层或多层之间的占地冲突。
    Overlap,
    /// 供电覆盖缺失。
    Power,
    /// 端口、字段配置与建筑原型不匹配。
    Port,
    /// 路径、存取线连通性问题。
    Path,
    /// 资源或建筑数量超出地区上限。
    Limit,
    /// 其他配置不合法。
    Config,
}

/// 一条结构化校验问题。
///
/// `cells` 为问题涉及的具体网格坐标（无明确位置时为空），供渲染层直接高亮；
/// `message` 保留完整中文描述，用于列表展示。
#[derive(Debug, Clone, Serialize)]
pub struct ValidationIssue {
    /// 严重级别。
    pub severity: IssueSeverity,
    /// 问题类别。
    pub code: IssueCode,
    /// 涉及网格坐标，可为空。
    pub cells: Vec<[u16; 2]>,
    /// 中文描述。
    pub message: String,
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
    /// 结构化问题列表，带严重级别、类别、网格坐标与中文描述。
    pub issues: Vec<ValidationIssue>,
}

impl ValidationReport {
    /// 按记录顺序收集全部阻塞性错误的描述文本。
    pub fn errors(&self) -> Vec<&str> {
        self.messages(IssueSeverity::Error)
    }

    /// 按记录顺序收集全部非阻塞告警的描述文本。
    pub fn warnings(&self) -> Vec<&str> {
        self.messages(IssueSeverity::Warning)
    }

    /// 按严重级别筛选问题描述。
    fn messages(&self, severity: IssueSeverity) -> Vec<&str> {
        self.issues
            .iter()
            .filter(move |issue| issue.severity == severity)
            .map(|issue| issue.message.as_str())
            .collect()
    }

    /// 阻塞性错误数量。
    pub fn error_count(&self) -> usize {
        self.issues
            .iter()
            .filter(|issue| issue.severity == IssueSeverity::Error)
            .count()
    }

    /// 非阻塞告警数量。
    pub fn warning_count(&self) -> usize {
        self.issues
            .iter()
            .filter(|issue| issue.severity == IssueSeverity::Warning)
            .count()
    }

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
        self.error_count() == 0
    }
}
