//! 配方与优先级领域数据结构定义（配方主体、环境依赖与默认优先级规则）。

use serde::{Deserialize, Serialize};

use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount, RateAmount};
use crate::items::ItemId;
use crate::recipes::RecipeId;

/// 配方所需的环境域类别（气体环境或明晦投影）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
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
