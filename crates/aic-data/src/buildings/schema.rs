//! 建筑与设备领域数据结构定义（电力特性、放置层、功能原型、空间覆盖与端口）。

use serde::{Deserialize, Serialize};

use crate::buildings::BuildingId;
use crate::common::{Direction, GameVersion};
use crate::items::{BELT_CAPACITY_PER_MIN, ItemMatter, PIPE_CAPACITY_PER_MIN};

/// 游戏内官方设备运行模式。
///
/// 同一设备在不同模式下会开放不同形态的物流端口。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildingMode {
    /// 基础模式。
    Normal,
    /// 固体模式。
    Solid,
    /// 液体模式。
    Liquid,
    /// 气体模式。
    Gas,
}

/// 游戏内官方建筑分类（对应建造栏 8 个四字大类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildingCategory {
    /// 物流设备
    Logistics,
    /// 资源开采
    ResourceExtraction,
    /// 仓库存取
    Warehouse,
    /// 基础生产
    BasicProduction,
    /// 合成制造
    AdvancedManufacturing,
    /// 电力供应
    Power,
    /// 功能设备
    Functional,
    /// 战斗辅助
    CombatSupport,
}

/// 建筑物理端口的物流通道类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortKind {
    /// 传送带端口。
    Belt,
    /// 管道端口。
    Pipe,
}

impl PortKind {
    /// 判断该通道能否承载指定物态：传送带只走固态，管道只走液/气态。
    pub const fn accepts(self, matter: ItemMatter) -> bool {
        match self {
            Self::Belt => matches!(matter, ItemMatter::Solid),
            Self::Pipe => matches!(matter, ItemMatter::Liquid | ItemMatter::Gas),
        }
    }

    /// 返回该通道的每分钟理论满载吞吐量。
    pub const fn capacity_per_min(self) -> f64 {
        match self {
            Self::Belt => BELT_CAPACITY_PER_MIN,
            Self::Pipe => PIPE_CAPACITY_PER_MIN,
        }
    }
}

/// 建筑物理端口的功能流向。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortFlow {
    /// 工艺原料输入口（消耗速率随实际产量等比缩放）。
    Input,
    /// 激活口（需持续通入指定流体/气体以激活设备运转，端口本身仍遵循管道上限）。
    ActivationInput,
    /// 产物输出口。
    Output,
}

/// 建筑本地坐标系 `(0..width, 0..height)` 内的单个物理端口定义。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PortDef {
    /// 端口所在的本地 X 格坐标。
    pub x: u8,
    /// 端口所在的本地 Y 格坐标。
    pub y: u8,
    /// 端口朝向（面向建筑外侧的对接方向）。
    pub dir: Direction,
    /// 通道类型（传送带或管道）。
    pub kind: PortKind,
    /// 功能流向（原料输入、激活输入或产物输出）。
    pub flow: PortFlow,
    /// 若为 `Some(mode)`，表示该端口仅在该运行模式下启用；`None` 表示全模式通用。
    pub mode: Option<BuildingMode>,
    /// 可选的输出口可配置槽位名（仅支持按口选品的建筑在输出口声明）。
    pub slot: Option<&'static str>,
}

/// 明晦炉单侧阵列区的明 / 晦极性配置。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormationPolarity {
    /// 明阵来源。
    Light,
    /// 晦阵来源。
    Dark,
}

/// 建筑的电力与手动开关特性。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PowerProfile {
    /// 无源且不支持手动开关的建筑。
    Passive,
    /// 不耗电但支持手动开关的受控建筑。
    SwitchablePassive,
    /// 耗电受控建筑：开启并接入电网时恒定消耗额定功率，支持手动开关。
    Consumer {
        /// 额定耗电功率（W）。
        demand_w: u32,
    },
    /// 燃料发电建筑：自身不耗电、支持手动开关，按燃烧配方动态发电。
    Generator,
    /// 固定供电源：恒定提供基础发电功率，无开关且不可拆除。
    BaseSupply {
        /// 恒定基础发电功率（W）。
        output_w: u32,
    },
}

impl PowerProfile {
    /// 是否支持手动开关（`disabled`）。
    pub const fn can_disable(self) -> bool {
        matches!(
            self,
            Self::SwitchablePassive | Self::Consumer { .. } | Self::Generator
        )
    }

    /// 是否需要接入供电桩电网才能正常运行。
    pub const fn requires_grid(self) -> bool {
        matches!(self, Self::Consumer { .. })
    }

    /// 额定耗电功率（非耗电设备为 0）。
    pub const fn demand_w(self) -> u32 {
        match self {
            Self::Consumer { demand_w } => demand_w,
            _ => 0,
        }
    }

    /// 恒定基础发电功率（非固定供电源为 0）。
    pub const fn base_output_w(self) -> u32 {
        match self {
            Self::BaseSupply { output_w } => output_w,
            _ => 0,
        }
    }
}

/// 设备竖直方向占据的碰撞高度范围（闭区间，含上下界）。
///
/// 同一格内两个设备的高度范围有交集即碰撞。管道只占据高度 3，因此可以从只占据
/// 高度 1 的传送带、仓储存取线等设备上方穿过，但会与占据 1~3 的生产设备或
/// 带支架的管道功能件冲突。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HeightRange {
    /// 最低占据高度。
    pub min: u8,
    /// 最高占据高度。
    pub max: u8,
}

impl HeightRange {
    /// 贴地设备：只占据高度 1（传送带、仓储存取线等可被管道跨越的设备）。
    pub const GROUND: Self = Self { min: 1, max: 1 };
    /// 落地全高设备：占据高度 1 到 3（生产设备、带支架的管道功能件等）。
    pub const FULL: Self = Self { min: 1, max: 3 };
    /// 悬空设备：只占据高度 3（管道与管道准入口）。
    pub const SUSPENDED: Self = Self { min: 3, max: 3 };

    /// 两个高度范围是否有交集（同一格内即碰撞）。
    pub const fn overlaps(self, other: Self) -> bool {
        self.min <= other.max && other.min <= self.max
    }
}

/// 建筑的可摆放范围。
///
/// 基地内部可建区与基地外的野外资源/设施带是两个独立区域：
/// 常规生产、物流与仓储设备只在基地内摆放，矿机、水泵、暗管等野外设施只在基地外摆放，
/// 供电桩等少量设备两边都能摆放。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlacementScope {
    /// 仅基地内部可建区。
    Base,
    /// 仅基地外的野外资源/设施带。
    Field,
    /// 基地内与野外均可摆放。
    Both,
}

/// 建筑本地坐标下的空间覆盖矩形（以建筑左上角 `(0, 0)`、旋转角 `0°` 为基准）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LocalRect {
    /// 矩形左上角相对建筑左上角的本地 X 偏移（可为负值）。
    pub x: i8,
    /// 矩形左上角相对建筑左上角的本地 Y 偏移（可为负值）。
    pub y: i8,
    /// 矩形覆盖宽度（格数）。
    pub width: u8,
    /// 矩形覆盖高度（格数）。
    pub height: u8,
}

/// 空间覆盖范围与目标对象的几何判定方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RangeMatch {
    /// 与目标建筑占地任意一格相交即命中。
    Intersects,
    /// 目标建筑占地完整落入范围内才命中。
    Contains,
    /// 匹配落入该矩形内的地面传送带格槽。
    BeltCells,
}

/// 空间覆盖范围承载的功能效果。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RangeEffect {
    /// 电网供电范围。
    PowerGrid,
    /// 气体扩散环境范围。
    GasField,
    /// 阵列区槽位（按建筑实例 `formations` 列表下标对应各侧 5×5 阵列区）。
    FormationZone {
        /// 对应的阵列区配置槽位下标（0 为主侧，1 为副侧）。
        slot: u8,
    },
}

/// 建筑的声明式空间影响范围。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BuildingRange {
    /// 旋转角 `0°` 下的本地覆盖矩形。
    pub rect: LocalRect,
    /// 与目标对象之间的几何命中判定方式。
    pub match_rule: RangeMatch,
    /// 该范围承载的功能效果。
    pub effect: RangeEffect,
}

/// 1×1 物流通道组件的功能类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogisticsKind {
    /// 普通传送带或管道路径段。
    Path,
    /// 1 进 3 出分流器。
    Splitter,
    /// 3 进 1 出汇流器。
    Converger,
    /// 十字正交双通道桥接器。
    Connector,
    /// 1 进 1 出准入口（过滤/限流/定量通行）。
    Admission,
}

/// 准入口的限速与定量通行静态规则。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AdmissionSpec {
    /// 允许设置的最小限流速率（个/分钟）。
    pub min_rate_per_min: u32,
    /// 允许设置的最大限流速率（个/分钟）。
    pub max_rate_per_min: u32,
    /// 限流速率的允许步进（个/分钟）。
    pub rate_step_per_min: u32,
    /// 是否支持配置定量通行上限（`limit`）。
    pub supports_limit: bool,
}

impl AdmissionSpec {
    /// 判断限流速率是否落在允许范围内且满足步进要求。
    pub const fn accepts_rate(self, rate: u32) -> bool {
        self.rate_step_per_min > 0
            && rate >= self.min_rate_per_min
            && rate <= self.max_rate_per_min
            && (rate - self.min_rate_per_min).is_multiple_of(self.rate_step_per_min)
    }
}

/// 暗管端点的流向角色。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConduitFlow {
    /// 暗管入口（收料送往配对出口或向外排污）。
    Inlet,
    /// 暗管出口（从配对入口收料或从基地外注料）。
    Outlet,
}

/// 仓库存取类建筑的接口角色。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WarehouseRole {
    /// 基地核心总仓与常驻基础供电源。
    Core,
    /// 共享总仓出货口。
    Unloader,
    /// 共享总仓入货口。
    Loader,
    /// 本地多槽缓冲箱，无线开启时按固定周期上传滞留物品。
    Stash {
        /// 独立缓存槽位格数。
        slot_count: u8,
        /// 单槽堆叠上限。
        slot_cap: u32,
        /// 无线传输模式下的周期性上传间隔（秒）。
        upload_interval_secs: u16,
    },
    /// 本地单槽流体或气体缓冲罐（不接入无线总仓上传）。
    Tank {
        /// 单槽最大储量上限。
        capacity: u32,
    },
    /// 自建存取线的源桩。
    BusSource,
    /// 自建存取线的连续基段。
    BusSegment,
}

/// 按物态分开的独立槽位数（液态与气态共用流态槽位）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SlotCounts {
    /// 固态物品槽位数。
    pub solid: u8,
    /// 液态或气态物品共享的槽位数。
    pub fluid: u8,
}

impl SlotCounts {
    /// 构造一组按物态分开的槽位数。
    pub const fn new(solid: u8, fluid: u8) -> Self {
        Self { solid, fluid }
    }
}

/// 常规生产设备在某一运行模式下的输入/输出槽位布局。
///
/// 同设备同模式的全部配方共用这套槽位：每个槽位只放一种物品，
/// 单槽堆叠上限统一由 `BuildingRole::Machine::slot_cap` 声明。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MachineSlotLayout {
    /// 对应的设备运行模式。
    pub mode: BuildingMode,
    /// 原料输入槽位。
    pub input: SlotCounts,
    /// 产物输出槽位。
    pub output: SlotCounts,
}

impl MachineSlotLayout {
    /// 构造一条运行模式的槽位布局。
    pub const fn new(
        mode: BuildingMode,
        solid_inputs: u8,
        fluid_inputs: u8,
        solid_outputs: u8,
        fluid_outputs: u8,
    ) -> Self {
        Self {
            mode,
            input: SlotCounts::new(solid_inputs, fluid_inputs),
            output: SlotCounts::new(solid_outputs, fluid_outputs),
        }
    }
}

/// 建筑的核心功能原型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildingRole {
    /// 纯结构或基建设施，不参与物品搬运。
    Infrastructure,
    /// 1×1 物流通道组件。
    Logistics {
        /// 所属物流通道类型（传送带或管道）。
        channel: PortKind,
        /// 具体功能件类型。
        kind: LogisticsKind,
        /// 准入口的限速范围、步进与定量通行规则（仅 `LogisticsKind::Admission` 携带）。
        #[serde(skip_serializing_if = "Option::is_none")]
        admission: Option<AdmissionSpec>,
    },
    /// 常规单通道生产设备，拥有独立输入与输出缓存，槽位按运行模式随建筑数据声明。
    Machine {
        /// 单格缓存最大堆叠数（固态、液态、气态均按此上限堆叠；激活口独立按并发通道计速不堆叠）。
        slot_cap: u32,
        /// 各运行模式的输入/输出槽位布局。
        slot_layouts: &'static [MachineSlotLayout],
    },
    /// 共享缓存反应设备，可按缓存内的原料自动执行多条不同配方，并在达到阻塞通道阈值时清槽。
    Reactor {
        /// 单格缓存最大堆叠数。
        slot_cap: u32,
        /// 共享缓冲槽数。
        shared_slots: u8,
        /// 输出阻塞通道数达到该阈值时清空缓冲槽；`None` 表示不清槽。
        auto_clear_blocked_channels: Option<u8>,
    },
    /// 燃料热能发电设备（固定 1 个燃料槽）。
    ThermalGenerator {
        /// 单燃料槽最大堆叠数。
        slot_cap: u32,
    },
    /// 气体环境发射器；可提供的气体环境、覆盖台数与维持配方见气体环境能力表。
    EnvironmentEmitter,
    /// 明晦炉等阵列来源设备；阵列区、相位与维持配方见阵列能力表。
    FormationEmitter,
    /// 共享总仓接口。
    Warehouse(WarehouseRole),
    /// 重建供应端口：只接收重建任务物品并使用自己的独立缓存，不接入共享总仓。
    RebuildingSupply,
    /// 流体/气体暗管端点（出入口各自拥有独立的单槽单品种内部缓存）。
    Conduit {
        /// 暗管端点的流向角色（入口或出口）。
        flow: ConduitFlow,
        /// 单槽单品种内部缓存上限。
        capacity: u32,
    },
    /// 源头资源开采设备。
    Extractor,
    /// 抽象阵列转化虚拟节点。
    VirtualFormation,
}

/// 建筑或物流组件静态定义。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BuildingDef {
    /// 建筑唯一强类型标识。
    pub id: BuildingId,
    /// 游戏内官方中文名称。
    pub name: &'static str,
    /// 游戏内官方 8 类建造分类。
    pub category: BuildingCategory,
    /// 设备本体首次引入的游戏版本号（仅作记录）。
    pub introduced_in: GameVersion,
    /// 设备支持的官方运行模式列表（至少包含一项）。
    pub modes: &'static [BuildingMode],
    /// 占地宽度（格数）。
    pub width: u8,
    /// 占地高度（格数）。
    pub height: u8,
    /// 电力与手动开关特性。
    pub power: PowerProfile,
    /// 设备竖直方向占据的碰撞高度范围。
    pub height_range: HeightRange,
    /// 可摆放范围（基地内 / 野外 / 两者皆可）。
    pub placement: PlacementScope,
    /// 建筑核心功能原型。
    pub role: BuildingRole,
    /// 物理端口列表（坐标位于 `0..width` × `0..height` 范围内）。
    pub ports: &'static [PortDef],
    /// 声明式空间覆盖范围列表。
    pub ranges: &'static [BuildingRange],
}

impl BuildingDef {
    /// 返回设备的默认运行模式（即支持列表首项）。
    pub const fn default_mode(&self) -> BuildingMode {
        self.modes[0]
    }

    /// 查询常规生产设备在指定运行模式下的槽位布局。
    pub fn machine_slot_layout(&self, mode: BuildingMode) -> Option<MachineSlotLayout> {
        match self.role {
            BuildingRole::Machine { slot_layouts, .. } => slot_layouts
                .iter()
                .copied()
                .find(|layout| layout.mode == mode),
            _ => None,
        }
    }

    /// 额定耗电功率（W）。
    pub const fn power_demand(&self) -> u32 {
        self.power.demand_w()
    }

    /// 恒定基础发电功率（W，非协议核心为 0）。
    pub const fn base_power_output(&self) -> u32 {
        self.power.base_output_w()
    }

    /// 是否支持手动关闭开关（`disabled`）。
    pub const fn can_disable(&self) -> bool {
        self.power.can_disable()
    }

    /// 是否属于高架管道层的管道物流设备（管道及管道功能件）。
    pub const fn is_pipe_layer(&self) -> bool {
        matches!(
            self.role,
            BuildingRole::Logistics {
                channel: PortKind::Pipe,
                ..
            }
        )
    }

    /// 两台设备同格时是否碰撞：高度范围有交集即冲突。
    pub const fn collides_with(&self, other: &Self) -> bool {
        self.height_range.overlaps(other.height_range)
    }

    /// 若为仓库存取建筑，返回其具体角色。
    pub const fn warehouse_role(&self) -> Option<WarehouseRole> {
        match self.role {
            BuildingRole::Warehouse(role) => Some(role),
            _ => None,
        }
    }

    /// 若为准入口建筑，返回其限速与定量通行静态规则。
    pub const fn admission_spec(&self) -> Option<AdmissionSpec> {
        match self.role {
            BuildingRole::Logistics { admission, .. } => admission,
            _ => None,
        }
    }

    /// 若为暗管端点，返回该端点独立内部缓存的容量上限。
    pub const fn conduit_capacity(&self) -> Option<u32> {
        match self.role {
            BuildingRole::Conduit { capacity, .. } => Some(capacity),
            _ => None,
        }
    }
}
