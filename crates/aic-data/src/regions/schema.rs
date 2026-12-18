//! 地区与工业基地领域数据结构定义（地区能力、基地规格、仓库存取线约束）。

use serde::{Deserialize, Serialize};

use crate::buildings::BuildingId;
use crate::common::{Direction, GameVersion, RateAmount};
use crate::regions::RegionId;

/// 工业基地层级标记。
///
/// 主基地与副基地的基础工业建造能力基本一致，“主/副”仅作为基地层级标记；
/// 真正决定可建造范围的工程约束体现在：网格大小、仓库存取线形态、
/// 所属地区能力（如四号谷地不支持管道与息壤系设备）以及设备数量上限。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BaseKind {
    /// 主基地（协议核心区）。
    MainBase,
    /// 副基地（各援建点、前站、建设站与指挥部）。
    SubBase,
}

impl BaseKind {
    /// 返回该层级基地的常驻协议核心建筑类型。
    pub const fn core_building(self) -> BuildingId {
        match self {
            Self::MainBase => BuildingId::ProtocolCore,
            Self::SubBase => BuildingId::ProtocolCoreSub,
        }
    }
}

/// 基地仓库存取线的部署形态与约束。
///
/// - **四号谷地**（`FixedPerimeter`）：仓库存取线固定预建在基地外沿指定边界上，不占用基地内部可建格，
///   与长度/段数无关，沿所列方向整边全覆盖；
/// - **武陵**（`BuildableComponents`）：基地内由玩家自主拼搭「仓库存取线源桩（核心）」与
///   「仓库存取线基段」，仿真不限制两者数量。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum WarehouseBusSpec {
    /// 固定预建于基地外沿指定边界的整边全覆盖存取线（不计段数，显式列出具体边界方向）。
    FixedPerimeter {
        /// 具备界外全覆盖存取线的基地边界方向列表（以北为上、东为右为坐标基准）。
        edges: &'static [Direction],
    },
    /// 基地内自由拼搭的组件式存取线（仓库存取线源桩 + 仓库存取线基段）。
    BuildableComponents,
}

/// 地区内单个可建造工业基地的规格与工程约束。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BaseAreaDef {
    /// 所属地区标识。
    pub region: RegionId,
    /// 所在区域英文标识。
    pub zone: &'static str,
    /// 所在区域中文名称。
    pub zone_name: &'static str,
    /// 建设点中文名称。
    pub name: &'static str,
    /// 基地层级标记（主基地 / 副基地）。
    pub kind: BaseKind,
    /// 基地随任务解锁的游戏版本号（仅作记录，列表按任务解锁顺序排列）。
    pub introduced_in: GameVersion,
    /// 主可建区域宽度（格）。
    pub width: u16,
    /// 主可建区域高度（格）。
    pub height: u16,
    /// 外圈边界宽度（用于气泵/水泵/管道出入口与边界存取线等外圈约束建模）。
    pub outer_ring: u8,
    /// 仓库存取线的部署位置与数量约束。
    pub warehouse_bus: WarehouseBusSpec,
    /// 单基地维度的特定设备建造数量上限（若无特殊上限或待补充则为 `&[]`）。
    pub building_limits: &'static [(BuildingId, u32)],
}

/// 工业地区静态预设（资源上限、设备上限、总仓容量、地区能力与下辖基地列表）。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct RegionDef {
    /// 地区唯一强类型标识。
    pub id: RegionId,
    /// 地区中文名称。
    pub name: &'static str,
    /// 共享总仓库单项物品容量上限。
    pub warehouse_cap_per_item: u32,
    /// 该地区是否支持管道物流与流体/气体工业设备（四号谷地为 `false`，武陵为 `true`）。
    pub supports_pipes: bool,
    /// 该地区是否支持环境气体覆盖（四号谷地为 `false`，武陵为 `true`）。
    pub supports_gas_environment: bool,
    /// 该地区是否支持明晦投影（四号谷地为 `false`，武陵为 `true`）。
    pub supports_luminance_projection: bool,
    /// 地区原始资源每分钟供应上限（按当前最新版本最高配额录入）。
    pub resource_limits: &'static [RateAmount],
    /// 地区内特定设备的全区建造数量上限（如天有洪炉上限）。
    pub building_limits: &'static [(BuildingId, u32)],
    /// 该地区下辖的所有可建造工业基地规格列表（按任务解锁先后排序）。
    pub bases: &'static [BaseAreaDef],
}
