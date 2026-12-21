//! 蓝图与基地实体工厂（`BaseFactory`）之间的操作。
//!
//! - `stamp`：只落摆放本体；
//! - `to_factory`：整张蓝图落位成空白基地；
//! - `to_factory_with_requirements`：在落位结果上应用启动要求，供测试与种子存档装配；
//! - `capture` / `from_factory`：从基地反向提取蓝图。

mod capture;

use std::collections::BTreeMap;

use aic_sim::factory::{BaseFactory, BuildingPlacement, PathSegment};

use crate::error::BlueprintError;
use crate::model::{Blueprint, BoundaryFlow};

/// 将蓝图粘贴落位到基地实景时的落位策略。
///
/// 游戏内正常放置只落摆放本体；独立仿真或种子装配额外落实推荐的预装、接口、库存与协议核心。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StampMode {
    /// 只落摆放本体，不应用任何 `requirements` 推荐配置。
    #[default]
    LayoutOnly,
    /// 在摆放本体之上完整应用 `requirements` 推荐配置。
    WithRequirements,
}

impl Blueprint {
    /// 将蓝图按指定旋转角与左上角偏移粘贴落位到目标基地实景中（仅写入摆放本体）。
    ///
    /// - 当 `rot == 0` 且 `offset == [0, 0]` 时，直接保留原蓝图坐标写入目标基地；
    /// - 当存在旋转或非零偏移时，先按自身包围盒旋转归一化后再平移至 `offset`。
    pub fn stamp(
        &self,
        target: &mut BaseFactory,
        offset: [u16; 2],
        rot: u16,
    ) -> Result<(), BlueprintError> {
        self.stamp_with_mode(target, offset, rot, StampMode::LayoutOnly)
    }

    /// 将蓝图按指定旋转角、偏移与 [`StampMode`] 粘贴落位到目标基地实景中。
    ///
    /// 当启用 `requirements` 应用选项时，箱内预装与外部接口按本次写入建筑的起始下标对齐，
    /// 协议核心随 `(offset, rot)` 同步变换，不会因目标基地非空或存在平移旋转而错位。
    pub fn stamp_with_mode(
        &self,
        target: &mut BaseFactory,
        offset: [u16; 2],
        rot: u16,
        mode: StampMode,
    ) -> Result<(), BlueprintError> {
        let apply_requirements = mode == StampMode::WithRequirements;
        let [ox, oy] = offset;
        let (transformed_placement, transformed_requirements) = if apply_requirements {
            self.validate_structure()?;
            let transformed = if rot == 0 && ox == 0 && oy == 0 {
                self.clone()
            } else {
                self.rotate_cw(rot)?
            };
            (transformed.placement, Some(transformed.requirements))
        } else {
            self.validate_placement()?;
            let placement = if rot == 0 && ox == 0 && oy == 0 {
                self.placement.clone()
            } else {
                self.placement.rotate_cw(rot)?
            };
            (placement, None)
        };

        let add_pos = |pos: [u16; 2]| -> Result<[u16; 2], BlueprintError> {
            let x = pos[0]
                .checked_add(ox)
                .ok_or(BlueprintError::CoordinateOverflow { x: ox, y: oy })?;
            let y = pos[1]
                .checked_add(oy)
                .ok_or(BlueprintError::CoordinateOverflow { x: ox, y: oy })?;
            Ok([x, y])
        };

        // 先在临时集合中完成全部坐标变换与引用校验，确保任何一步出错都不污染 `target`。
        let mut new_buildings = Vec::with_capacity(
            transformed_placement.buildings.len() + usize::from(apply_requirements),
        );
        let mut id_to_local_idx = BTreeMap::new();
        for (local_idx, building) in transformed_placement.buildings.iter().enumerate() {
            let mut placement = building.placement.clone();
            placement.pos = add_pos(building.placement.pos)?;
            new_buildings.push(placement);
            id_to_local_idx.insert(building.id.as_str(), local_idx);
        }

        let mut new_belts = Vec::with_capacity(transformed_placement.belts.len());
        for seg in &transformed_placement.belts {
            new_belts.push(shift_segment(seg, &add_pos)?);
        }

        let mut new_pipes = Vec::with_capacity(transformed_placement.pipes.len());
        for seg in &transformed_placement.pipes {
            new_pipes.push(shift_segment(seg, &add_pos)?);
        }

        let mut new_conduits = Vec::new();
        for (from, to) in transformed_placement.conduit_points() {
            new_conduits.push([add_pos(from)?, add_pos(to)?]);
        }

        if let Some(requirements) = &transformed_requirements {
            for stash in &requirements.stash {
                let &local_idx = id_to_local_idx
                    .get(stash.building.as_str())
                    .ok_or_else(|| BlueprintError::DanglingReference(stash.building.clone()))?;
                for (&item, &count) in &stash.items {
                    let entry = new_buildings[local_idx]
                        .initial_items
                        .entry(item)
                        .or_insert(0);
                    *entry = (*entry).max(count);
                }
            }

            for boundary in &requirements.boundary {
                let &local_idx = id_to_local_idx
                    .get(boundary.building.as_str())
                    .ok_or_else(|| BlueprintError::DanglingReference(boundary.building.clone()))?;
                match boundary.flow {
                    BoundaryFlow::Input => {
                        new_buildings[local_idx].source = boundary.item;
                        if let Some(per_min) = boundary.per_min {
                            new_buildings[local_idx].rate = Some(per_min);
                        }
                    }
                    BoundaryFlow::Output => new_buildings[local_idx].sink = true,
                }
            }

            if let Some(core) = &requirements.core {
                new_buildings.push(BuildingPlacement {
                    kind: core.kind,
                    pos: add_pos(core.pos)?,
                    rot: core.rot,
                    mode: None,
                    item: None,
                    rate: None,
                    limit: None,
                    disabled: false,
                    storage_mode: false,
                    initial_items: BTreeMap::new(),
                    formations: Vec::new(),
                    auto_clear: false,
                    outputs: core.outputs.clone(),
                    source: None,
                    sink: false,
                });
            }
        }

        // 所有可能失败的检查均已通过，一次性原子提交到 `target`。
        target.buildings.extend(new_buildings);
        target.belts.extend(new_belts);
        target.pipes.extend(new_pipes);
        target.conduits.extend(new_conduits);
        if let Some(requirements) = &transformed_requirements {
            for (&item, &count) in &requirements.initial_stock {
                let entry = target.initial_warehouse.entry(item).or_insert(0);
                *entry = (*entry).max(count);
            }
        }

        Ok(())
    }

    /// 将蓝图原位落位到一座空白基地实体（偏移 `(0, 0)`、旋转 `0°`），只含摆放本体。
    pub fn to_factory(&self) -> Result<BaseFactory, BlueprintError> {
        let mut factory = BaseFactory::default();
        self.stamp(&mut factory, [0, 0], 0)?;
        Ok(factory)
    }

    /// 在摆放本体之上应用启动要求（箱内预装、对外接口、总仓库存、建议核心），供测试与种子存档使用。
    ///
    /// 游戏内放置蓝图只用 `stamp` / `to_factory`，不会自动落实这些要求。
    pub fn to_factory_with_requirements(&self) -> Result<BaseFactory, BlueprintError> {
        let mut factory = BaseFactory::default();
        self.stamp_with_mode(&mut factory, [0, 0], 0, StampMode::WithRequirements)?;
        Ok(factory)
    }
}

/// 平移单条路径段。
fn shift_segment(
    seg: &PathSegment,
    add_pos: &impl Fn([u16; 2]) -> Result<[u16; 2], BlueprintError>,
) -> Result<PathSegment, BlueprintError> {
    let mut pts = Vec::with_capacity(seg.pts.len());
    for &point in &seg.pts {
        pts.push(add_pos(point)?);
    }
    Ok(PathSegment {
        dir_in: seg.dir_in,
        dir_out: seg.dir_out,
        pts,
    })
}
