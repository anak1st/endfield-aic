//! 蓝图文档模型：摆放本体、展示信息与启动要求。
//!
//! 三个部分职责独立：`placement` 参与落位与校验，`info` 只用于展示，
//! `requirements` 只说明启动前需要准备什么。

mod document;
mod geometry;
mod validate;

use std::collections::BTreeMap;

use aic_data::{BuildingId, BuildingRole, CATALOG, ItemId, WarehouseRole};
use aic_sim::factory::{BuildingPlacement, PathSegment};
use serde::{Deserialize, Serialize};

/// 蓝图在 2D 网格上的轴对齐最小包围盒。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BlueprintBounds {
    /// 包围盒左上角 X 坐标。
    pub min_x: u16,
    /// 包围盒左上角 Y 坐标。
    pub min_y: u16,
    /// 包围盒宽度（空蓝图为 `0`）。
    pub width: u16,
    /// 包围盒高度（空蓝图为 `0`）。
    pub height: u16,
}

impl BlueprintBounds {
    /// 判断蓝图是否为空。
    pub const fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }
}

/// 可复用、不绑定具体基地的 2D 蓝图模板。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Blueprint {
    /// 摆放本体：落位、碰撞与端口校验只读这一段。
    #[serde(default)]
    pub placement: Placement,
    /// 展示信息：名称、图标、描述、作者与标签。
    #[serde(default, skip_serializing_if = "BlueprintInfo::is_empty")]
    pub info: BlueprintInfo,
    /// 启动要求：适用基地、启动前库存、箱内预装与对外接口。
    #[serde(default, skip_serializing_if = "BlueprintRequirements::is_empty")]
    pub requirements: BlueprintRequirements,
}

/// 蓝图的摆放本体。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Placement {
    /// 建筑与 1×1 物流功能件（统一使用内部 `BuildingId`）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub buildings: Vec<BlueprintBuilding>,
    /// 地面层传送带折线路径。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub belts: Vec<PathSegment>,
    /// 高架层管道折线路径。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pipes: Vec<PathSegment>,
    /// 内部暗管配对：`[入口建筑 id, 出口建筑 id]`。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conduits: Vec<[String; 2]>,
}

/// 蓝图中的单个建筑：稳定 `id` + 运行时摆放字段。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlueprintBuilding {
    /// 蓝图内唯一的稳定标识，requirements 与暗管配对都引用它。
    pub id: String,
    /// 建筑类型、坐标、旋转与运行配置。
    #[serde(flatten)]
    pub placement: BuildingPlacement,
}

/// 蓝图的展示信息。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BlueprintInfo {
    /// 展示名称（省略时由调用方回退到文件名或 ID）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 列表与详情使用的图标，可指向任意设备或物品。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<BlueprintIcon>,
    /// 一句话描述。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 作者或来源标注。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// 检索与分类标签。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

impl BlueprintInfo {
    /// 是否没有任何展示信息。
    pub fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.icon.is_none()
            && self.description.is_none()
            && self.author.is_none()
            && self.tags.is_empty()
    }
}

/// 蓝图图标引用：直接复用设备或物品的官方图标。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlueprintIcon {
    /// 使用某台设备的图标。
    Building(BuildingId),
    /// 使用某个物品的图标。
    Item(ItemId),
}

/// 蓝图的启动要求与摆放建议：说明“用之前要知道什么”，不改变世界状态。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BlueprintRequirements {
    /// 设计适用的地区与基地；省略表示通用模板。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intended: Option<BlueprintScope>,
    /// 建议的基地协议核心位置、朝向与出货口配置（核心不可由蓝图建造，仅作定位建议与测试落位）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub core: Option<CoreRequirement>,
    /// 启动前的一段说明。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// 启动前建议具备的地区总仓库存（不会被自动写入）。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub initial_stock: BTreeMap<ItemId, u64>,
    /// 箱子类建筑的启动预装内容。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stash: Vec<StashRequirement>,
    /// 对外接口：需要外部供给或接走的物料。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boundary: Vec<BoundaryRequirement>,
    /// 使用注意事项。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

impl BlueprintRequirements {
    /// 是否没有任何启动要求或摆放建议。
    pub fn is_empty(&self) -> bool {
        self.intended.is_none()
            && self.core.is_none()
            && self.summary.is_none()
            && self.initial_stock.is_empty()
            && self.stash.is_empty()
            && self.boundary.is_empty()
            && self.notes.is_empty()
    }
}

/// 辅助序列化判定：旋转角为 `0` 时省略。
fn is_zero_u16(v: &u16) -> bool {
    *v == 0
}

fn default_core_kind() -> BuildingId {
    BuildingId::ProtocolCore
}

/// 蓝图建议的基地协议核心位置与出货口配置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreRequirement {
    /// 建议核心建筑类型（默认 `protocol_core`，副基地可为 `protocol_core_sub`）。
    #[serde(default = "default_core_kind")]
    pub kind: BuildingId,
    /// 相对蓝图原点的建议左上角网格坐标 `[x, y]`。
    pub pos: [u16; 2],
    /// 顺时针旋转角（`0` / `90` / `180` / `270`，默认 `0`）。
    #[serde(default, skip_serializing_if = "is_zero_u16")]
    pub rot: u16,
    /// 协议核心输出口选品建议（键匹配端口 `slot` 名称）。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub outputs: BTreeMap<String, ItemId>,
}

/// 判断建筑是否属于不可由蓝图新建的基地协议核心。
pub fn is_protocol_core(kind: BuildingId) -> bool {
    matches!(
        CATALOG.building(kind).role,
        BuildingRole::Warehouse(WarehouseRole::Core)
    )
}

/// 蓝图声明的适用地区与基地。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlueprintScope {
    /// 地区标识（如 `wuling`）。
    pub region: String,
    /// 基地区域标识（如 `city`）。
    pub zone: String,
}

/// 某个箱子的启动预装内容。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StashRequirement {
    /// 目标建筑的蓝图内 id。
    pub building: String,
    /// 预装物品与数量。
    pub items: BTreeMap<ItemId, u32>,
}

/// 对外接口方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoundaryFlow {
    /// 外部持续供给（对应 `source`）。
    Input,
    /// 外部持续接走（对应 `sink`）。
    Output,
}

/// 一条对外接口要求。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoundaryRequirement {
    /// 目标建筑的蓝图内 id。
    pub building: String,
    /// 供给或接走方向。
    pub flow: BoundaryFlow,
    /// 物料（接走方向可省略）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<ItemId>,
    /// 期望速率（个/分钟，整数；应用时写入建筑的 `rate`）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_min: Option<u32>,
}
