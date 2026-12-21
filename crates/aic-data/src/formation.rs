//! 明晦炉的阵列来源能力表。
//!
//! 阵列与环境是两套独立规则：这里维护各阵列类型对应的来源设备、单台覆盖阵列区数、
//! 维持配方与规划默认优先次序，具体建筑和配方只通过 ID 引用。

use crate::buildings::BuildingId;
use crate::recipes::{FormationKind, RecipeId};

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

/// 某类阵列所需的阵列来源能力。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormationDomainDef {
    /// 阵列类型（明阵 / 晦阵 / 衡阵）。
    pub kind: FormationKind,
    /// 可提供该阵列类型的来源设备列表。
    pub emitters: &'static [FormationEmitterDef],
}

impl FormationDomainDef {
    /// 查找指定建筑在该阵列类型下的来源能力。
    pub fn emitter(&self, building: BuildingId) -> Option<&'static FormationEmitterDef> {
        self.emitters
            .iter()
            .find(|emitter| emitter.building == building)
    }
}

/// 全类阵列共用的来源能力：优先分影明晦炉，兼容单侧明晦炉。
///
/// 单侧明晦炉与分影明晦炉可在同一片 5×5 阵列区混用；衡阵需要同一片区域同时获得明、晦两侧来源，
/// 既可由多台分影明晦炉与单侧明晦炉组合提供，也可全部由单侧明晦炉分侧叠出。
const FORMATION_EMITTERS_ALL: &[FormationEmitterDef] = &[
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

/// 全量阵列类型与来源能力表。
pub const FORMATION_DOMAINS: &[FormationDomainDef] = &[
    FormationDomainDef {
        kind: FormationKind::Light,
        emitters: FORMATION_EMITTERS_ALL,
    },
    FormationDomainDef {
        kind: FormationKind::Dark,
        emitters: FORMATION_EMITTERS_ALL,
    },
    FormationDomainDef {
        kind: FormationKind::Equilibrium,
        emitters: FORMATION_EMITTERS_ALL,
    },
];

/// 按阵列类型查找阵列来源能力表。
pub fn formation_domain(kind: FormationKind) -> &'static FormationDomainDef {
    FORMATION_DOMAINS
        .iter()
        .find(|domain| domain.kind == kind)
        .expect("每个 FormationKind 均已在 FORMATION_DOMAINS 中注册")
}
