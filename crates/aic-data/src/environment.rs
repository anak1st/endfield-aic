//! 气体环境域与发射设备能力表。
//!
//! 维护四类气体环境对应的发射设备、单台覆盖能力、维持配方与默认优先次序，
//! 具体建筑和配方只通过 ID 引用。

use crate::buildings::BuildingId;
use crate::recipes::{EnvironmentKind, RecipeId};

/// 某类气体环境域下的一个候选发射设备。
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

/// 单个气体环境域类别的全部发射能力。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnvironmentDomainDef {
    /// 气体环境类别。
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
