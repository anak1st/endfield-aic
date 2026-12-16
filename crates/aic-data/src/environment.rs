//! 环境域与发射设备的能力关系表。
//!
//! 配方只声明“需要哪类环境、几个单位”；这里集中回答“哪些设备能提供这类环境、
//! 每台能覆盖多少、需要执行哪些维持配方”。具体建筑与配方都只通过 ID 引用。

use crate::buildings::BuildingId;
use crate::recipes::{EnvironmentKind, RecipeId};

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

/// 明晦投影可由单侧炉或分影明晦炉提供；双侧单位拆算规则不变。
const EMITTERS_LUMINANCE: &[EnvironmentEmitterDef] = &[
    EnvironmentEmitterDef {
        building: BuildingId::ForgeOfLuminanceBipolar,
        capacity: 2,
        maintenance_recipes: &[RecipeId::RunForgeOfLuminance],
        preferred: true,
    },
    EnvironmentEmitterDef {
        building: BuildingId::ForgeOfLuminance,
        capacity: 1,
        maintenance_recipes: &[RecipeId::RunForgeOfLuminance],
        preferred: false,
    },
];

/// 全量环境域与发射设备能力表。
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
    EnvironmentDomainDef {
        kind: EnvironmentKind::LightProjection,
        emitters: EMITTERS_LUMINANCE,
    },
    EnvironmentDomainDef {
        kind: EnvironmentKind::DarkProjection,
        emitters: EMITTERS_LUMINANCE,
    },
    EnvironmentDomainDef {
        kind: EnvironmentKind::DualProjection,
        emitters: EMITTERS_LUMINANCE,
    },
];

/// 按环境域类别查找发射能力表。
pub fn environment_domain(kind: EnvironmentKind) -> &'static EnvironmentDomainDef {
    ENVIRONMENT_DOMAINS
        .iter()
        .find(|domain| domain.kind == kind)
        .expect("每个 EnvironmentKind 均已在 ENVIRONMENT_DOMAINS 中注册")
}
