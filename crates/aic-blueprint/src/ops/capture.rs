//! 从基地实体反向提取蓝图：框选截取与整基地保存。

use std::collections::BTreeMap;

use aic_data::{BuildingRole, CATALOG};
use aic_sim::factory::{BaseFactory, BuildingPlacement, rotate_footprint};

use crate::error::BlueprintError;
use crate::model::{
    Blueprint, BlueprintBuilding, BlueprintRequirements, BoundaryFlow, BoundaryRequirement,
    CoreRequirement, Placement, StashRequirement, is_protocol_core,
};

impl Blueprint {
    /// 从基地实体中框选矩形区域 `[x, y, width, height]`，提取完全落入框内的设施并归一化为相对坐标蓝图。
    ///
    /// 箱内预装与对外接口会从建筑配置中剥离，写入 `requirements`；若框选内存在多台协议核心则返回错误。
    pub fn capture(factory: &BaseFactory, rect: [u16; 4]) -> Result<Self, BlueprintError> {
        let [rx, ry, rw, rh] = rect;
        if rw == 0 || rh == 0 {
            return Ok(Self::default());
        }
        let rx_end = rx.saturating_add(rw);
        let ry_end = ry.saturating_add(rh);

        let contains_point =
            |p: [u16; 2]| p[0] >= rx && p[0] < rx_end && p[1] >= ry && p[1] < ry_end;
        let contains_rect = |pos: [u16; 2], fw: u16, fh: u16| {
            pos[0] >= rx
                && pos[1] >= ry
                && pos[0].saturating_add(fw) <= rx_end
                && pos[1].saturating_add(fh) <= ry_end
        };

        let selected = factory
            .buildings
            .iter()
            .filter(|b| {
                let def = CATALOG.building(b.kind);
                let (fw, fh) = rotate_footprint(def.width as u16, def.height as u16, b.rot);
                contains_rect(b.pos, fw, fh)
            })
            .cloned()
            .collect::<Vec<_>>();

        let (buildings, requirements, pos_to_id) = split_requirements(selected)?;

        let conduits = factory
            .conduits
            .iter()
            .filter(|pair| contains_point(pair[0]) && contains_point(pair[1]))
            .filter_map(|&[a, b]| Some([pos_to_id.get(&a)?.clone(), pos_to_id.get(&b)?.clone()]))
            .collect();

        let belts = factory
            .belts
            .iter()
            .filter(|seg| !seg.pts.is_empty() && seg.pts.iter().all(|&p| contains_point(p)))
            .cloned()
            .collect();
        let pipes = factory
            .pipes
            .iter()
            .filter(|seg| !seg.pts.is_empty() && seg.pts.iter().all(|&p| contains_point(p)))
            .cloned()
            .collect();

        Ok(Self {
            placement: Placement {
                buildings,
                belts,
                pipes,
                conduits,
            },
            info: Default::default(),
            requirements,
        }
        .normalize())
    }

    /// 将整座基地实景提取保存为一张完整蓝图（若包含多台协议核心则返回错误）。
    pub fn from_factory(factory: &BaseFactory) -> Result<Self, BlueprintError> {
        let (buildings, mut requirements, pos_to_id) =
            split_requirements(factory.buildings.clone())?;
        let conduits = factory
            .conduits
            .iter()
            .filter_map(|&[a, b]| Some([pos_to_id.get(&a)?.clone(), pos_to_id.get(&b)?.clone()]))
            .collect();
        requirements.initial_stock = factory.initial_warehouse.clone();

        Ok(Self {
            placement: Placement {
                buildings,
                belts: factory.belts.clone(),
                pipes: factory.pipes.clone(),
                conduits,
            },
            info: Default::default(),
            requirements,
        })
    }
}

/// 由蓝图内序号生成稳定 id。
fn building_id(index: usize) -> String {
    format!("b{index}")
}

/// 把不可建造的协议核心与启动配置剥离到 `requirements`，为剩余可建建筑补上稳定 id 并返回暗管坐标索引。
#[allow(clippy::type_complexity)]
fn split_requirements(
    placements: Vec<BuildingPlacement>,
) -> Result<
    (
        Vec<BlueprintBuilding>,
        BlueprintRequirements,
        BTreeMap<[u16; 2], String>,
    ),
    BlueprintError,
> {
    let mut buildings = Vec::with_capacity(placements.len());
    let mut stash = Vec::new();
    let mut boundary = Vec::new();
    let mut core = None;
    let mut core_count = 0usize;
    let mut pos_to_id = BTreeMap::new();

    for mut placement in placements {
        if is_protocol_core(placement.kind) {
            core_count += 1;
            if core.is_none() {
                core = Some(CoreRequirement {
                    kind: placement.kind,
                    pos: placement.pos,
                    rot: placement.rot,
                    outputs: placement.outputs,
                });
            }
            continue;
        }

        let id = building_id(buildings.len());
        if matches!(
            CATALOG.building(placement.kind).role,
            BuildingRole::Conduit { .. }
        ) {
            pos_to_id.insert(placement.pos, id.clone());
        }

        if !placement.initial_items.is_empty() {
            stash.push(StashRequirement {
                building: id.clone(),
                items: std::mem::take(&mut placement.initial_items),
            });
        }
        if let Some(item) = placement.source.take() {
            boundary.push(BoundaryRequirement {
                building: id.clone(),
                flow: BoundaryFlow::Input,
                item: Some(item),
                per_min: placement.rate.map(f64::from),
            });
        }
        if placement.sink {
            placement.sink = false;
            boundary.push(BoundaryRequirement {
                building: id.clone(),
                flow: BoundaryFlow::Output,
                item: None,
                per_min: None,
            });
        }

        buildings.push(BlueprintBuilding { id, placement });
    }

    if core_count > 1 {
        return Err(BlueprintError::MultipleProtocolCores { count: core_count });
    }

    Ok((
        buildings,
        BlueprintRequirements {
            core,
            stash,
            boundary,
            ..Default::default()
        },
        pos_to_id,
    ))
}
