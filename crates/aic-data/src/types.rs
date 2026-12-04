//! 静态游戏数据核心数据结构定义。
//!
//! 本模块坚持**数据驱动（Data-Driven）**原则：所有终末地特色机制（多模式端口、
//! 激活消耗、环境覆盖、自动溢流处理、地区上限与默认配方优先级）都抽象为通用字段，
//! 避免在规划器或仿真引擎中针对某一条具体配方或设备写死特判逻辑。

use serde::{Deserialize, Serialize};
use std::fmt;

use crate::ids::{BuildingId, ItemId, RecipeId, RegionId};

/// 建筑或配方首次引入的游戏版本号。
///
/// 仅用于文档记录与版本追溯，**不作为**规划器默认配方优先级的隐式排序依据；
/// 配方优先级统一在 `priorities.rs` 中显式声明。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum GameVersion {
    /// 公测基础工业版本（四号谷地 + 武陵一期）。
    #[serde(rename = "1.0")]
    V1_0,
    /// 武陵二期（水驱矿机、精炼炉液体模式、废料处理机、暗管等）。
    #[serde(rename = "1.1")]
    V1_1,
    /// 武陵三期与实验园区（扩容反应池、提纯机、净水节点、二型耐酸水泵等）。
    #[serde(rename = "1.2")]
    V1_2,
    /// 气体工业大版本（气体收集泵、气体散布机、固气/液气转化机、管道准入口限速等）。
    #[serde(rename = "1.4")]
    V1_4,
    /// 武陵矿点与气矿扩充版本。
    #[serde(rename = "1.5")]
    V1_5,
    /// 武陵矿点与气矿进一步扩充版本。
    #[serde(rename = "1.6")]
    V1_6,
    /// 武陵旧水坝与明晦科技版本（明晦炉、分影明晦炉、平衡炉、明/晦/衡阵列等）。
    #[serde(rename = "1.7")]
    V1_7,
}

impl GameVersion {
    /// 返回形如 `"v1.4"` 的版本号展示文本。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::V1_0 => "v1.0",
            Self::V1_1 => "v1.1",
            Self::V1_2 => "v1.2",
            Self::V1_4 => "v1.4",
            Self::V1_5 => "v1.5",
            Self::V1_6 => "v1.6",
            Self::V1_7 => "v1.7",
        }
    }
}

impl fmt::Display for GameVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 游戏内官方设备运行模式（设备变体）。
///
/// 同一设备在不同模式下会开放不同形态的物流端口（如精炼炉在液体模式下开放水管口）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildingMode {
    /// 基础模式（纯固体或常规模式）。
    Normal,
    /// 固体模式（如固气转化机气转固方向）。
    Solid,
    /// 液体模式（如精炼炉水洗、种植机水培、反应池等）。
    Liquid,
    /// 气体模式（如提纯机气态提纯、气体散布机、分影明晦炉等）。
    Gas,
}

/// 物品的物理传输形态（决定使用传送带还是管道运输）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemMatter {
    /// 固态物品（走传送带）。
    Solid,
    /// 液态流体（走管道）。
    Liquid,
    /// 气态流体（走管道）。
    Gas,
}

/// 游戏内官方物品分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemCategory {
    /// 自然资源（矿石、清水、沉积酸、息壤气、惰气、农作物等）。
    NaturalResource,
    /// 工业产物（各类粉末、金属块、息壤、废液、零件与工业组件）。
    IndustrialProduct,
    /// 可用道具（各类电池、药剂等消耗/使用品）。
    UsableItem,
    /// 功能道具（如各地区调度券）。
    FunctionalItem,
}

/// 物品静态定义。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ItemDef {
    /// 物品唯一强类型标识。
    pub id: ItemId,
    /// 游戏内官方中文名称。
    pub name: &'static str,
    /// 物理传输形态（固态 / 液态 / 气态）。
    pub matter: ItemMatter,
    /// 游戏内官方物品分类。
    pub category: ItemCategory,
    /// 单格堆叠上限；液体与气体无堆叠概念，记为 `None`。
    pub stack: Option<u32>,
}

/// 2D 基地网格上的四个基本朝向（以设备旋转角 `0°` 为基准）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    North,
    East,
    South,
    West,
}

/// 建筑物理端口的物流通道类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortKind {
    /// 传送带端口。
    Belt,
    /// 管道端口。
    Pipe,
}

/// 建筑物理端口的功能流向。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortFlow {
    /// 工艺原料输入口（消耗速率随实际产量等比缩放）。
    Input,
    /// 激活口（需持续通入指定流体/气体以激活设备运转，如固定 `6/min` 息壤气，端口本身仍遵循管道上限）。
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
    /// 功能流向（原料输入 / 激活口 / 产物输出）。
    pub flow: PortFlow,
    /// 若为 `Some(mode)`，表示该端口仅在设备切换至对应模式时启用；`None` 表示全模式通用。
    pub mode: Option<BuildingMode>,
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

/// 设备输出缓冲满时的通用阻塞处理策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverflowPolicy {
    /// 标准阻塞：下游堵满时设备停机等待输出槽腾空。
    Block,
    /// 自动处理复数配方阻塞：达到阻塞阈值时自动清空溢流缓存（如扩容反应池、废料处理机）。
    AutoClear,
}

/// 区域覆盖类环境设备（如气体散布机、分影明晦炉）的通用覆盖元数据。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct EnvironmentCoverage {
    /// 沿 X 轴向外延伸的网格覆盖距离（用于 2D 仿真范围扫描）。
    pub reach_x: u8,
    /// 沿 Y 轴向外延伸的网格覆盖距离（用于 2D 仿真范围扫描）。
    pub reach_y: u8,
    /// 静态规划阶段单座环境设备默认可覆盖的标准受控设备数参考值。
    pub planning_capacity: u8,
    /// 该环境设备激活时自身执行的周期性维持配方。
    pub maintenance_recipe: RecipeId,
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
    /// 额定耗电功率（不含发电量）。
    pub power_usage: u32,
    /// 额定发电功率（非发电设备为 0）。
    pub power_output: u32,
    /// 物理端口列表（坐标位于 `0..width` × `0..height` 范围内）。
    pub ports: &'static [PortDef],
    /// 若为环境覆盖设备，则提供其覆盖范围与维持配方元数据。
    pub coverage: Option<EnvironmentCoverage>,
    /// 输出满时的阻塞策略。
    pub overflow: OverflowPolicy,
}

/// 单次制作周期内的物品数量。
///
/// 使用浮点数以统一表达概率转化类配方的期望产出（例如 `0.8` 成品 + `0.2` 返料）。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct ItemAmount {
    /// 涉及的物品标识。
    pub item: ItemId,
    /// 单周期消耗或产出的数量。
    pub amount: f64,
}

/// 按分钟计量的持续流量速率（单位：个/分钟）。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct RateAmount {
    /// 涉及的物品标识。
    pub item: ItemId,
    /// 每分钟持续速率。
    pub per_min: f64,
}

/// 配方所需的环境域类别（气体环境或明晦投影）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnvironmentKind {
    /// 惰气环境（由气体散布机提供）。
    InertGas,
    /// 酸气环境（由气体散布机提供）。
    AcidGas,
    /// 单侧明投影（由明晦炉/分影明晦炉提供）。
    LightProjection,
    /// 单侧晦投影（由明晦炉/分影明晦炉提供）。
    DarkProjection,
    /// 明 + 晦双侧投影（由分影明晦炉提供）。
    DualProjection,
}

/// 配方对周边环境域的依赖描述。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct EnvironmentRequirement {
    /// 所需的环境域类别。
    pub kind: EnvironmentKind,
    /// 负责提供该环境的发射设备标识。
    pub emitter: BuildingId,
    /// 每台运行该配方的设备所需占用的环境/投影单位数。
    pub units: u8,
}

/// 配方的功能大类（辅助区分源头采集、加工、阵列、发电与环境维持）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecipeKind {
    /// 源头资源采集（矿机、水泵、气泵）。
    Extraction,
    /// 常规设备加工制造。
    Crafting,
    /// 传送带穿过阵列区域的原地概率/特性转化。
    Formation,
    /// 热能池燃烧发电。
    PowerGeneration,
    /// 环境覆盖设备的周期性气体维持消耗。
    EnvironmentMaintenance,
    /// 废料/污水销毁处理。
    Disposal,
}

/// 配方静态定义。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct RecipeDef {
    /// 配方唯一强类型标识。
    pub id: RecipeId,
    /// 配方中文展示名称。
    pub name: &'static str,
    /// 配方功能大类。
    pub kind: RecipeKind,
    /// 该配方首次引入的游戏版本号（仅作记录，不用于优先级排序）。
    pub introduced_in: GameVersion,
    /// 可执行该配方的设备列表（第一项为默认主设备，后续为兼容设备，如扩容反应池）。
    pub buildings: &'static [BuildingId],
    /// 执行该配方时设备所处的运行模式（用于端口校验与审查展示）。
    pub building_mode: Option<BuildingMode>,
    /// 单次制作周期时长（秒）。
    pub duration_secs: f64,
    /// 单周期原料输入列表（按实际产量线性缩放）。
    pub inputs: &'static [ItemAmount],
    /// 单周期产物输出列表（含副产物与未转化返料）。
    pub outputs: &'static [ItemAmount],
    /// 单台设备激活时的固定每分钟激活消耗（走 `ActivationInput` 激活口，例如 `6/min` 息壤气）。
    pub activation_inputs: &'static [RateAmount],
    /// 若该配方依赖外部环境域，则在此声明所需环境与发射设备。
    pub environment: Option<EnvironmentRequirement>,
}

impl RecipeDef {
    /// 计算单台满载设备每分钟执行的周期数。
    pub fn cycles_per_min(&self) -> f64 {
        60.0 / self.duration_secs
    }

    /// 计算单台满载设备每分钟产出指定物品的速率。
    pub fn output_rate_per_min(&self, item: ItemId) -> f64 {
        self.outputs
            .iter()
            .filter(|o| o.item == item)
            .map(|o| o.amount * self.cycles_per_min())
            .sum()
    }

    /// 计算单台满载设备每分钟消耗指定物品的工艺进料速率（不含固定激活消耗）。
    pub fn input_rate_per_min(&self, item: ItemId) -> f64 {
        self.inputs
            .iter()
            .filter(|i| i.item == item)
            .map(|i| i.amount * self.cycles_per_min())
            .sum()
    }

    /// 返回该配方的默认主执行设备。
    pub fn default_building(&self) -> BuildingId {
        self.buildings[0]
    }
}

/// 多配方物品的显式默认优先级规则。
///
/// 由代码显式写死顺序，运行时可被规划器参数或配置文件自由覆盖或禁用。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PriorityRule {
    /// 目标产出物品。
    pub item: ItemId,
    /// 按优先级从高到低排列的候选配方列表。
    pub recipes: &'static [RecipeId],
}

/// 地区内单个可建造基地的网格规格。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BaseAreaDef {
    /// 基地唯一英文标识。
    pub id: &'static str,
    /// 基地中文名称。
    pub name: &'static str,
    /// 主可建区域宽度（格）。
    pub width: u16,
    /// 主可建区域高度（格）。
    pub height: u16,
    /// 外圈边界宽度（用于气泵/水泵/管道出入口等外圈约束建模）。
    pub outer_ring: u8,
    /// 外圈管道物流件数量上限（若无限制则为 `None`）。
    pub max_pipe_logistics: Option<u16>,
}

/// 工业地区静态预设（资源上限、设备上限、总仓容量与下辖基地列表）。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct RegionDef {
    /// 地区唯一强类型标识。
    pub id: RegionId,
    /// 地区中文名称。
    pub name: &'static str,
    /// 共享总仓库单项物品容量上限。
    pub warehouse_cap_per_item: u32,
    /// 地区原始资源每分钟供应上限（按当前最新版本最高配额录入）。
    pub resource_limits: &'static [RateAmount],
    /// 地区内特定设备的全区建造数量上限（如天有洪炉上限）。
    pub building_limits: &'static [(BuildingId, u32)],
    /// 该地区下辖的所有可建造基地规格列表。
    pub bases: &'static [BaseAreaDef],
}
