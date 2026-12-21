//! 蓝图结构校验：id 唯一、引用完整、图标存在。

use std::collections::BTreeSet;

use aic_data::{BuildingRole, CATALOG, PlacementScope, RegionId};

use super::{Blueprint, BlueprintIcon, is_protocol_core};
use crate::error::BlueprintError;

impl Blueprint {
    /// 校验建筑 id 唯一、禁止不可建造核心进入摆放本体，以及暗管、启动要求与图标引用都合法。
    pub fn validate_structure(&self) -> Result<(), BlueprintError> {
        if let Some(icon) = &self.info.icon {
            let known = match icon {
                BlueprintIcon::Building(id) => CATALOG.buildings().any(|def| def.id == *id),
                BlueprintIcon::Item(id) => CATALOG.items().any(|def| def.id == *id),
            };
            if !known {
                return Err(BlueprintError::UnknownIcon);
            }
        }

        if let Some(core) = &self.requirements.core {
            if !is_protocol_core(core.kind) {
                return Err(BlueprintError::InvalidCoreRequirement(format!(
                    "{:?} 不是协议核心建筑",
                    core.kind
                )));
            }
            if let Some(scope) = &self.requirements.intended
                && let Some(region) = RegionId::from_slug(&scope.region)
                && let Some(base) = CATALOG.base(region, &scope.zone)
            {
                let expected = base.kind.core_building();
                if core.kind != expected {
                    return Err(BlueprintError::InvalidCoreRequirement(format!(
                        "{} 基地「{}」应使用{}，不能使用{}",
                        base.zone_name,
                        base.zone,
                        CATALOG.building(expected).name,
                        CATALOG.building(core.kind).name,
                    )));
                }
            }
            validate_rotation(core.rot)?;
        }

        let mut seen = BTreeSet::new();
        for building in &self.placement.buildings {
            validate_rotation(building.placement.rot)?;
            if building.id.is_empty() {
                return Err(BlueprintError::EmptyBuildingId);
            }
            if is_protocol_core(building.placement.kind) {
                return Err(BlueprintError::NonBuildableInPlacement(
                    building.placement.kind,
                ));
            }
            let def = CATALOG.building(building.placement.kind);
            if matches!(def.role, BuildingRole::VirtualFormation) {
                return Err(BlueprintError::UnplaceableBuilding(building.placement.kind));
            }
            if matches!(
                def.role,
                BuildingRole::Logistics {
                    kind: aic_data::LogisticsKind::Path,
                    ..
                }
            ) {
                return Err(BlueprintError::PathPrototypeInPlacement(
                    building.placement.kind,
                ));
            }
            if def.placement == PlacementScope::Field {
                return Err(BlueprintError::FieldOnlyBuildingInPlacement(
                    building.placement.kind,
                ));
            }
            if !seen.insert(building.id.as_str()) {
                return Err(BlueprintError::DuplicateBuildingId(building.id.clone()));
            }
        }

        let require = |id: &str| {
            if seen.contains(id) {
                Ok(())
            } else {
                Err(BlueprintError::DanglingReference(id.to_string()))
            }
        };
        for [from, to] in &self.placement.conduits {
            require(from)?;
            require(to)?;
        }
        for stash in &self.requirements.stash {
            require(&stash.building)?;
        }
        for boundary in &self.requirements.boundary {
            require(&boundary.building)?;
        }
        Ok(())
    }
}

/// 校验所有摆放建筑与协议核心的旋转角都在支持集合内。
fn validate_rotation(rot: u16) -> Result<(), BlueprintError> {
    if matches!(rot, 0 | 90 | 180 | 270) {
        Ok(())
    } else {
        Err(BlueprintError::InvalidRotation(rot))
    }
}
