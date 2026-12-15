//! 配方与优先级领域数据结构定义（配方主体、环境依赖与默认优先级规则）。

use serde::{Deserialize, Serialize};

use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount, RateAmount};
use crate::items::ItemId;
use crate::recipes::RecipeId;

/// 配方所需的环境域类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnvironmentKind {
    /// 惰气产生的稳定环境。
    InertGas,
    /// 酸气产生的酸性环境。
    AcidGas,
    /// 水蒸气产生的湿润环境（用于农业）。
    WaterVapor,
    /// 息壤气产生的息壤环境（用于农业）。
    Xiragen,
    /// 单侧明投影。
    LightProjection,
    /// 单侧晦投影。
    DarkProjection,
    /// 明晦双侧投影。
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

/// 阵列投影区的合成相位类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormationPhase {
    /// 纯明投影叠加相位。
    Light,
    /// 纯晦投影叠加相位。
    Dark,
    /// 明晦同时叠加的平衡相位。
    Equilibrium,
}

/// 单个阵列相位的周期转化规则。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct FormationPhaseRule {
    /// 对应的阵列相位。
    pub phase: FormationPhase,
    /// 周期性原地转化结算间隔（秒）。
    pub period_secs: u16,
    /// 按叠加层数（1-based，超出切片长度时取末项）对应的转化百分比。
    pub layer_ratios_pct: &'static [u8],
    /// 原地转化映射：`(原始物品, 转化后物品)`。
    pub conversions: &'static [(ItemId, ItemId)],
}

impl FormationPhaseRule {
    /// 根据叠加层数返回对应的转化百分比（层数为 0 时返回 0）。
    pub const fn ratio_pct_for_layers(&self, layers: usize) -> u8 {
        if layers == 0 || self.layer_ratios_pct.is_empty() {
            return 0;
        }
        let idx = if layers >= self.layer_ratios_pct.len() {
            self.layer_ratios_pct.len() - 1
        } else {
            layers - 1
        };
        self.layer_ratios_pct[idx]
    }

    /// 查找指定物品在该相位下的原地转化目标。
    pub fn convert(&self, item: ItemId) -> Option<ItemId> {
        self.conversions
            .iter()
            .find_map(|&(from, to)| (from == item).then_some(to))
    }
}

/// 环境维持配方激活后向外提供的环境域类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnvironmentEmission {
    /// 气体环境域。
    Gas(EnvironmentKind),
    /// 明晦投影环境域。
    LuminanceProjection,
}

impl EnvironmentEmission {
    /// 判断该发射环境域是否可满足目标环境需求。
    pub const fn satisfies(self, req: EnvironmentKind) -> bool {
        match self {
            Self::Gas(k) => k as u8 == req as u8,
            Self::LuminanceProjection => matches!(
                req,
                EnvironmentKind::LightProjection
                    | EnvironmentKind::DarkProjection
                    | EnvironmentKind::DualProjection
            ),
        }
    }
}

/// 配方的功能大类与语义载荷。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecipeKind {
    /// 源头资源采集。
    Extraction,
    /// 常规设备加工制造。
    Crafting,
    /// 传送带穿过阵列区域的原地转化。
    Formation {
        /// 对应的阵列相位类型。
        phase: FormationPhase,
    },
    /// 燃料燃烧发电。
    PowerGeneration {
        /// 燃烧期间的额定发电功率（W）。
        power_w: u32,
    },
    /// 环境覆盖设备的周期性气体维持消耗。
    EnvironmentMaintenance {
        /// 激活后向外发射的环境域类型。
        emits: EnvironmentEmission,
    },
    /// 废料或废液销毁处理。
    Disposal,
}

impl RecipeKind {
    /// 是否为源头采集配方。
    pub const fn is_extraction(self) -> bool {
        matches!(self, Self::Extraction)
    }

    /// 是否为阵列原地转化配方。
    pub const fn is_formation(self) -> bool {
        matches!(self, Self::Formation { .. })
    }

    /// 是否为环境维持配方。
    pub const fn is_environment_maintenance(self) -> bool {
        matches!(self, Self::EnvironmentMaintenance { .. })
    }

    /// 返回发电配方的额定发电功率（非发电配方为 0）。
    pub const fn power_output_w(self) -> u32 {
        match self {
            Self::PowerGeneration { power_w } => power_w,
            _ => 0,
        }
    }

    /// 返回环境维持配方向外发射的环境域类型。
    pub const fn emitted_environment(self) -> Option<EnvironmentEmission> {
        match self {
            Self::EnvironmentMaintenance { emits } => Some(emits),
            _ => None,
        }
    }
}

/// 离散仿真中的随机产出分支（静态规划仍使用 `RecipeDef::outputs` 期望值）。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct OutputBranch {
    /// 该分支被抽中的相对权重（须为正整数）。
    pub weight: u32,
    /// 抽中该分支时本周期实际产出的物品列表。
    pub outputs: &'static [ItemAmount],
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
    /// 可执行该配方的设备列表（第一项为默认主设备，后续为兼容设备）。
    pub buildings: &'static [BuildingId],
    /// 执行该配方时设备所处的运行模式。
    pub building_mode: Option<BuildingMode>,
    /// 单次制作周期时长（秒）。
    pub duration_secs: f64,
    /// 单周期原料输入列表。
    pub inputs: &'static [ItemAmount],
    /// 单周期产物输出列表。
    pub outputs: &'static [ItemAmount],
    /// 规划默认采用的最低维持激活消耗（每分钟），实际消耗会随上游供气速度提高。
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
