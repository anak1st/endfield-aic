//! 建筑与设备领域数据结构定义（分类、模式、端口、溢流策略与环境覆盖）。

use serde::{Deserialize, Serialize};

use crate::buildings::BuildingId;
use crate::common::{Direction, GameVersion};
use crate::recipes::RecipeId;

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

/// 明晦投影相位类型（用于明晦炉与分影明晦炉的单侧投影配置）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectionKind {
    /// 明投影。
    Light,
    /// 晦投影。
    Dark,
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

impl BuildingDef {
    /// 返回设备的默认运行模式（即支持列表首项）。
    pub const fn default_mode(&self) -> BuildingMode {
        self.modes[0]
    }
}
