//! 气体环境能力表与明晦炉的阵列来源能力表。
//!
//! 气体环境与阵列是两套独立规则：气体环境对应环境作用，阵列对应 5×5 虚拟阵列设备。
//! 这里分别维护两类来源设备的覆盖能力与维持配方，具体建筑和配方都只通过 ID 引用。

use crate::buildings::BuildingId;
use crate::recipes::{EnvironmentKind, FormationPhase, RecipeId};

/// 某类环境域下的一个候选发射设备。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnvironmentEmitterDef {
    /// 发射设备建筑标识。
    pub building: BuildingId,
    /// 单台设备可提供的环境单位数。
    pub capacity: u8,
    /// 该设备为提供此类环境可执行的维持配方列表（按尝试顺序排列）。
    pub maintenance_recipes: &'static [RecipeId],
    /// 规划默认优先选择的发射设备。
    pub preferred: bool,
}

/// 单个环境域类别的全部发射能力。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnvironmentDomainDef {
    /// 环境域类别。
    pub kind: EnvironmentKind,
    /// 可提供该环境域的发射设备列表。
    pub emitters: &'static [EnvironmentEmitterDef],
}

impl EnvironmentDomainDef {
    /// 查找指定建筑在该环境域下的发射能力。
    pub fn emitter(&self, building: BuildingId) -> Option<&'static EnvironmentEmitterDef> {
        self.emitters
            .iter()
            .find(|emitter| emitter.building == building)
    }
}

const EMITTERS_INERT: &[EnvironmentEmitterDef] = &[EnvironmentEmitterDef {
    building: BuildingId::GasDispersingUnit,
    capacity: 4,
    maintenance_recipes: &[RecipeId::DisperseInergen],
    preferred: true,
}];

const EMITTERS_ACID: &[EnvironmentEmitterDef] = &[EnvironmentEmitterDef {
    building: BuildingId::GasDispersingUnit,
    capacity: 4,
    maintenance_recipes: &[RecipeId::DisperseAcridgen],
    preferred: true,
}];

const EMITTERS_STEAM: &[EnvironmentEmitterDef] = &[EnvironmentEmitterDef {
    building: BuildingId::GasDispersingUnit,
    capacity: 4,
    maintenance_recipes: &[RecipeId::DisperseSteam],
    preferred: true,
}];

const EMITTERS_XIRAGEN: &[EnvironmentEmitterDef] = &[EnvironmentEmitterDef {
    building: BuildingId::GasDispersingUnit,
    capacity: 4,
    maintenance_recipes: &[RecipeId::DisperseXiragen],
    preferred: true,
}];

/// 全量气体环境域与发射设备能力表。
pub const ENVIRONMENT_DOMAINS: &[EnvironmentDomainDef] = &[
    EnvironmentDomainDef {
        kind: EnvironmentKind::InertGas,
        emitters: EMITTERS_INERT,
    },
    EnvironmentDomainDef {
        kind: EnvironmentKind::AcidGas,
        emitters: EMITTERS_ACID,
    },
    EnvironmentDomainDef {
        kind: EnvironmentKind::WaterVapor,
        emitters: EMITTERS_STEAM,
    },
    EnvironmentDomainDef {
        kind: EnvironmentKind::Xiragen,
        emitters: EMITTERS_XIRAGEN,
    },
];

/// 按气体环境类别查找发射能力表。
pub fn environment_domain(kind: EnvironmentKind) -> &'static EnvironmentDomainDef {
    ENVIRONMENT_DOMAINS
        .iter()
        .find(|domain| domain.kind == kind)
        .expect("每个 EnvironmentKind 均已在 ENVIRONMENT_DOMAINS 中注册")
}

/// 阵列来源设备：分影明晦炉有两片阵列区，单侧明晦炉有一片阵列区。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormationEmitterDef {
    /// 阵列来源设备建筑标识。
    pub building: BuildingId,
    /// 单台设备可提供的阵列区单位数。
    pub capacity: u8,
    /// 该设备为维持阵列可执行的维持配方列表（按尝试顺序排列）。
    pub maintenance_recipes: &'static [RecipeId],
    /// 规划默认优先选择的阵列来源设备。
    pub preferred: bool,
}

/// 某类阵列相位所需的阵列来源能力。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormationDomainDef {
    /// 阵列合成相位。
    pub phase: FormationPhase,
    /// 可提供该相位的阵列来源设备列表。
    pub emitters: &'static [FormationEmitterDef],
}

impl FormationDomainDef {
    /// 查找指定建筑在该阵列相位下的来源能力。
    pub fn emitter(&self, building: BuildingId) -> Option<&'static FormationEmitterDef> {
        self.emitters
            .iter()
            .find(|emitter| emitter.building == building)
    }
}

/// 明阵列来源能力。
const FORMATION_EMITTERS_LIGHT: &[FormationEmitterDef] = &[
    FormationEmitterDef {
        building: BuildingId::ForgeOfLuminanceBipolar,
        capacity: 2,
        maintenance_recipes: &[RecipeId::RunForgeOfLuminance],
        preferred: true,
    },
    FormationEmitterDef {
        building: BuildingId::ForgeOfLuminance,
        capacity: 1,
        maintenance_recipes: &[RecipeId::RunForgeOfLuminance],
        preferred: false,
    },
];

/// 晦阵列来源能力：与明阵列相同。
const FORMATION_EMITTERS_DARK: &[FormationEmitterDef] = &[
    FormationEmitterDef {
        building: BuildingId::ForgeOfLuminanceBipolar,
        capacity: 2,
        maintenance_recipes: &[RecipeId::RunForgeOfLuminance],
        preferred: true,
    },
    FormationEmitterDef {
        building: BuildingId::ForgeOfLuminance,
        capacity: 1,
        maintenance_recipes: &[RecipeId::RunForgeOfLuminance],
        preferred: false,
    },
];

/// 衡阵列来源能力：只有分影明晦炉能同时提供明、晦两侧。
///
/// 同一台设备的两片阵列区互不相交，不能独自给同一块 5×5 区域凑出一层衡阵列；
/// 衡阵列的层数与台数由规划器结合相邻区串接规则核算。
const FORMATION_EMITTERS_DUAL: &[FormationEmitterDef] = &[FormationEmitterDef {
    building: BuildingId::ForgeOfLuminanceBipolar,
    capacity: 2,
    maintenance_recipes: &[RecipeId::RunForgeOfLuminance],
    preferred: true,
}];

/// 全量阵列相位与阵列来源能力表。
pub const FORMATION_DOMAINS: &[FormationDomainDef] = &[
    FormationDomainDef {
        phase: FormationPhase::Light,
        emitters: FORMATION_EMITTERS_LIGHT,
    },
    FormationDomainDef {
        phase: FormationPhase::Dark,
        emitters: FORMATION_EMITTERS_DARK,
    },
    FormationDomainDef {
        phase: FormationPhase::Equilibrium,
        emitters: FORMATION_EMITTERS_DUAL,
    },
];

/// 按阵列相位查找阵列来源能力表。
pub fn formation_domain(phase: FormationPhase) -> &'static FormationDomainDef {
    FORMATION_DOMAINS
        .iter()
        .find(|domain| domain.phase == phase)
        .expect("每个 FormationPhase 均已在 FORMATION_DOMAINS 中注册")
}
