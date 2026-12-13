//! 蓝图结构校验：id 唯一、引用完整、图标存在。

use std::collections::BTreeSet;

use aic_data::CATALOG;

use super::{Blueprint, BlueprintIcon};
use crate::error::BlueprintError;

impl Blueprint {
    /// 校验建筑 id 唯一，以及暗管、启动要求与图标引用都存在。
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

        let mut seen = BTreeSet::new();
        for building in &self.placement.buildings {
            if building.id.is_empty() {
                return Err(BlueprintError::EmptyBuildingId);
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
