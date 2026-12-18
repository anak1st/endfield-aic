//! 配方与优先级领域数据结构定义（配方主体、环境依赖与默认优先级规则）。

use serde::ser::SerializeSeq;
use serde::{Deserialize, Serialize, Serializer};

use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount, RateAmount};
use crate::items::ItemId;

/// 激活槽位允许的消耗速度下限（每分钟）；规划默认按这个最低维持速率计算。
pub const ACTIVATION_RATE_MIN_PER_MIN: u32 = 6;
/// 激活槽位允许的消耗速度上限（每分钟）；实际速度随上游供气量提高。
pub const ACTIVATION_RATE_MAX_PER_MIN: u32 = 30;
use crate::recipes::RecipeId;

/// 配方所需的气体环境类别。
///
/// 投影是独立的空间场与虚拟设备，不属于环境状态，也不进入此枚举。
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
}

/// 气体环境域的具体类别。
///
/// 独立于 [`EnvironmentKind`]，避免把投影需求错误地装进气体发射枚举。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GasKind {
    /// 惰气。
    InertGas,
    /// 酸气。
    AcidGas,
    /// 水蒸气。
    WaterVapor,
    /// 息壤气。
    Xiragen,
}

impl GasKind {
    /// 转换为配方气体环境需求使用的环境类别。
    pub const fn environment_kind(self) -> EnvironmentKind {
        match self {
            Self::InertGas => EnvironmentKind::InertGas,
            Self::AcidGas => EnvironmentKind::AcidGas,
            Self::WaterVapor => EnvironmentKind::WaterVapor,
            Self::Xiragen => EnvironmentKind::Xiragen,
        }
    }
}

impl From<EnvironmentKind> for GasKind {
    fn from(kind: EnvironmentKind) -> Self {
        match kind {
            EnvironmentKind::InertGas => Self::InertGas,
            EnvironmentKind::AcidGas => Self::AcidGas,
            EnvironmentKind::WaterVapor => Self::WaterVapor,
            EnvironmentKind::Xiragen => Self::Xiragen,
        }
    }
}

impl EnvironmentKind {
    /// 所有气体环境需求类别（用于穷举校验与按类别查找能力）。
    pub const ALL: &'static [Self] = &[
        Self::InertGas,
        Self::AcidGas,
        Self::WaterVapor,
        Self::Xiragen,
    ];
}

/// 配方对周边气体环境的依赖描述。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct EnvironmentRequirement {
    /// 所需的气体环境类别。
    pub kind: EnvironmentKind,
    /// 每台运行该配方的设备所需占用的环境单位数。
    pub units: u8,
}

/// 阵列配方对阵列区的依赖描述。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct FormationRequirement {
    /// 阵列合成相位。
    pub phase: FormationPhase,
    /// 该配方每台虚拟阵列设备所需的阵列投影单位数。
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

impl FormationPhase {
    /// 所有阵列相位（用于穷举校验与按相位查找投影能力）。
    pub const ALL: &'static [Self] = &[Self::Light, Self::Dark, Self::Equilibrium];
}

/// 单个阵列相位的周期转化规则。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct FormationPhaseRule {
    /// 对应的阵列相位。
    pub phase: FormationPhase,
    /// 周期性原地转化结算间隔（秒）。
    pub period_secs: u16,
    /// 每一叠层占用的投影单位数（单侧相位为 1，衡相位同时占用明、晦两侧为 2）。
    pub formation_units_per_layer: u8,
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

    /// 指定叠层下的转化比例（`0.0..=1.0`）。
    pub const fn conversion_ratio(&self, layers: usize) -> f64 {
        self.ratio_pct_for_layers(layers) as f64 / 100.0
    }

    /// 指定叠层下保持未转化的返料比例（`0.0..=1.0`）。
    pub const fn return_ratio(&self, layers: usize) -> f64 {
        (100 - self.ratio_pct_for_layers(layers)) as f64 / 100.0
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
    /// 气体环境设备的周期性维持消耗。
    EnvironmentMaintenance {
        /// 激活后向外提供的气体环境类别。
        gas: GasKind,
    },
    /// 明晦炉的周期性维持消耗；其阵列相位由炉体配置决定。
    FormationMaintenance,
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

    /// 是否为气体环境维持配方。
    pub const fn is_environment_maintenance(self) -> bool {
        matches!(self, Self::EnvironmentMaintenance { .. })
    }

    /// 是否为明晦炉的阵列维持配方。
    pub const fn is_formation_maintenance(self) -> bool {
        matches!(self, Self::FormationMaintenance)
    }

    /// 返回发电配方的额定发电功率（非发电配方为 0）。
    pub const fn power_output_w(self) -> u32 {
        match self {
            Self::PowerGeneration { power_w } => power_w,
            _ => 0,
        }
    }

    /// 返回气体环境维持配方向外提供的气体环境类别。
    pub const fn emitted_gas(self) -> Option<GasKind> {
        match self {
            Self::EnvironmentMaintenance { gas } => Some(gas),
            _ => None,
        }
    }
}

/// 一个产出结果中的单条物品产出。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct RecipeOutput {
    /// 产出物品。
    pub item: ItemId,
    /// 单周期产出数量。
    pub amount: f64,
    /// 是否为该结果的主产物。
    pub primary: bool,
}

/// 配方的一次可能产出结果；同一配方的多个结果按权重互斥抽取。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct RecipeOutcome {
    /// 该结果被抽中的相对权重（须为正整数）。
    pub weight: u32,
    /// 抽中该结果时本周期实际产出的物品列表。
    pub outputs: &'static [RecipeOutput],
}

/// 配方的可执行设备集合：显式区分默认主设备与兼容设备。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecipeBuildings {
    /// 默认主执行设备。
    pub default: BuildingId,
    /// 可替代默认设备执行同一配方的兼容设备列表。
    pub compatible: &'static [BuildingId],
}

impl RecipeBuildings {
    /// 构造一个设备集合。
    pub const fn new(default: BuildingId, compatible: &'static [BuildingId]) -> Self {
        Self {
            default,
            compatible,
        }
    }

    /// 判断指定设备是否可执行该配方。
    pub fn contains(&self, building: &BuildingId) -> bool {
        self.default == *building || self.compatible.contains(building)
    }

    /// 依次迭代默认设备与全部兼容设备。
    pub fn iter(&self) -> impl Iterator<Item = BuildingId> + '_ {
        std::iter::once(self.default).chain(self.compatible.iter().copied())
    }

    /// 设备总数。
    pub const fn len(&self) -> usize {
        1 + self.compatible.len()
    }

    /// 是否没有任何设备（恒为假，保留以表达集合语义）。
    pub const fn is_empty(&self) -> bool {
        false
    }
}

impl Serialize for RecipeBuildings {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        seq.serialize_element(&self.default)?;
        for building in self.compatible {
            seq.serialize_element(building)?;
        }
        seq.end()
    }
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
    /// 可执行该配方的设备集合。
    pub buildings: RecipeBuildings,
    /// 执行该配方时设备所处的运行模式。
    pub building_mode: Option<BuildingMode>,
    /// 单次制作周期时长（秒）。
    pub duration_secs: f64,
    /// 单周期原料输入列表。
    pub inputs: &'static [ItemAmount],
    /// 单周期产物结果列表。固定产出只有一个权重为 1 的结果；随机产出有多个按权重互斥的结果。
    pub outputs: &'static [RecipeOutcome],
    /// 规划默认采用的最低维持激活消耗（每分钟），实际消耗会随上游供气速度提高。
    pub activation_inputs: &'static [RateAmount],
    /// 若该配方依赖气体环境，则在此声明所需气体环境类别与每台设备占用的单位数。
    pub environment: Option<EnvironmentRequirement>,
    /// 若该配方是阵列转化，则在此声明所需阵列相位与每台虚拟设备占用的投影单位数。
    pub formation: Option<FormationRequirement>,
}

impl RecipeDef {
    /// 计算单台满载设备每分钟执行的周期数。
    pub fn cycles_per_min(&self) -> f64 {
        60.0 / self.duration_secs
    }

    /// 按产出结果的权重计算单周期期望产出列表（每个物品只出现一次）。
    pub fn expected_outputs(&self) -> Vec<(ItemId, f64)> {
        let total_weight: u32 = self.outputs.iter().map(|outcome| outcome.weight).sum();
        if total_weight == 0 {
            return Vec::new();
        }
        let mut expected: Vec<(ItemId, f64)> = Vec::new();
        for outcome in self.outputs {
            let share = f64::from(outcome.weight) / f64::from(total_weight);
            for output in outcome.outputs {
                let amount = output.amount * share;
                if let Some(entry) = expected.iter_mut().find(|(item, _)| *item == output.item) {
                    entry.1 += amount;
                } else {
                    expected.push((output.item, amount));
                }
            }
        }
        expected
    }

    /// 判断指定物品是否出现在该配方的任一产出结果中（无论概率或主副）。
    pub fn produces_item(&self, item: ItemId) -> bool {
        self.outputs
            .iter()
            .flat_map(|outcome| outcome.outputs.iter())
            .any(|output| output.item == item)
    }

    /// 计算单台满载设备每分钟产出指定物品的期望速率。
    pub fn output_rate_per_min(&self, item: ItemId) -> f64 {
        self.expected_outputs()
            .iter()
            .find(|(output_item, _)| *output_item == item)
            .map_or(0.0, |(_, amount)| amount * self.cycles_per_min())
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
        self.buildings.default
    }

    /// 返回该配方的唯一主产物；没有产物时返回 `None`。
    pub fn primary_output(&self) -> Option<ItemId> {
        self.outputs
            .iter()
            .flat_map(|outcome| outcome.outputs.iter())
            .filter(|output| output.primary)
            .map(|output| output.item)
            .next()
    }

    /// 判断指定物品是否在任一产出结果中被标为主产物。
    pub fn has_primary_output(&self, item: ItemId) -> bool {
        self.outputs
            .iter()
            .flat_map(|outcome| outcome.outputs.iter())
            .any(|output| output.item == item && output.primary)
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
