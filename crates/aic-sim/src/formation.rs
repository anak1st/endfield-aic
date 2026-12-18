//! 5×5 阵列的理论与实际相位层数读模型。
//!
//! 理论状态只由已放置并配置相位的来源设备决定；实际状态只统计未手动关闭且已由息壤气
//! 维持激活的来源设备。结算与实时帧投影共用这里的规则。

use aic_data::{FormationPhase, ProjectionKind};

use crate::compiler::CompiledFormationZone;
use crate::world::SimWorld;

/// 一种阵列来源层数分布。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FormationLayers {
    /// 明相位来源层数。
    pub light: usize,
    /// 晦相位来源层数。
    pub dark: usize,
}

impl FormationLayers {
    /// 按明、晦层数确定合成相位与有效叠层数；没有来源时返回 `None`。
    pub fn phase_state(self) -> Option<FormationPhaseState> {
        match (self.light > 0, self.dark > 0) {
            (false, false) => None,
            (true, true) => Some(FormationPhaseState {
                phase: FormationPhase::Equilibrium,
                layers: self.light.min(self.dark),
            }),
            (true, false) => Some(FormationPhaseState {
                phase: FormationPhase::Light,
                layers: self.light,
            }),
            (false, true) => Some(FormationPhaseState {
                phase: FormationPhase::Dark,
                layers: self.dark,
            }),
        }
    }
}

/// 阵列的合成相位与有效叠层数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormationPhaseState {
    /// 合成相位。
    pub phase: FormationPhase,
    /// 有效叠层数。
    pub layers: usize,
}

/// 统计一个阵列区的理论明、晦层数：全部已放置并配置相位的来源都计入。
pub fn theoretical_layers(zone: &CompiledFormationZone) -> FormationLayers {
    let mut layers = FormationLayers::default();
    for &(_, phase) in &zone.contributors {
        match phase {
            ProjectionKind::Light => layers.light += 1,
            ProjectionKind::Dark => layers.dark += 1,
        }
    }
    layers
}

/// 统计一个阵列区当前实际生效的明、晦层数：只计入可运行且已激活的来源设备。
pub fn active_layers(world: &SimWorld, zone: &CompiledFormationZone) -> FormationLayers {
    let mut layers = FormationLayers::default();
    for &(forge_idx, phase) in &zone.contributors {
        if world.device_can_operate(forge_idx) && world.device_states()[forge_idx].is_activated() {
            match phase {
                ProjectionKind::Light => layers.light += 1,
                ProjectionKind::Dark => layers.dark += 1,
            }
        }
    }
    layers
}
