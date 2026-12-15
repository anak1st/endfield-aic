//! 蓝图与基地实体工厂（`BaseFactory`）之间的操作。
//!
//! - `stamp`：只落摆放本体；
//! - `to_factory`：整张蓝图落位成空白基地；
//! - `to_test_factory`：在落位结果上应用启动要求，供 CLI 测试与种子存档；
//! - `capture` / `from_factory`：从基地反向提取蓝图。

mod capture;

use std::collections::BTreeMap;

use aic_sim::factory::{BaseFactory, BuildingPlacement, PathSegment};

use crate::error::BlueprintError;
use crate::model::{Blueprint, BoundaryFlow};

/// 将蓝图粘贴落位到基地实景时的选项开关。
///
/// 游戏内正常放置蓝图使用 [`StampOptions::layout_only`]（只落摆放本体，不改动玩家仓库与核心）；
/// 独立仿真或种子装配使用 [`StampOptions::with_requirements`]，一并落实推荐的预装、接口、库存与协议核心。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StampOptions {
    /// 是否应用推荐的箱内启动预装（`requirements.stash`）。
    pub apply_stash: bool,
    /// 是否应用推荐的外部供料/排放接口（`requirements.boundary`）。
    pub apply_boundary: bool,
    /// 是否合并推荐的地区总仓启动库存（`requirements.initial_stock`）。
    pub apply_initial_stock: bool,
    /// 是否落位推荐的协议核心配置（`requirements.core`）。
    pub apply_core: bool,
}

impl StampOptions {
    /// 仅落摆放本体（`placement`），不应用任何 `requirements` 推荐配置。
    pub const fn layout_only() -> Self {
        Self {
            apply_stash: false,
            apply_boundary: false,
            apply_initial_stock: false,
            apply_core: false,
        }
    }

    /// 在摆放本体之上完整应用 `requirements` 推荐配置（供测试仿真与种子存档装配）。
    pub const fn with_requirements() -> Self {
        Self {
            apply_stash: true,
            apply_boundary: true,
            apply_initial_stock: true,
            apply_core: true,
        }
    }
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
        self.stamp_with_options(target, offset, rot, StampOptions::layout_only())
    }

    /// 将蓝图按指定旋转角、偏移与 [`StampOptions`] 粘贴落位到目标基地实景中。
    ///
    /// 当启用 `requirements` 应用选项时，箱内预装与外部接口按本次写入建筑的起始下标对齐，
    /// 协议核心随 `(offset, rot)` 同步变换，不会因目标基地非空或存在平移旋转而错位。
    pub fn stamp_with_options(
        &self,
        target: &mut BaseFactory,
        offset: [u16; 2],
        rot: u16,
        options: StampOptions,
    ) -> Result<(), BlueprintError> {
        self.validate_structure()?;
        let [ox, oy] = offset;
        let transformed = if rot == 0 && ox == 0 && oy == 0 {
            self.clone()
        } else {
            self.rotate_cw(rot)?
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

        let base_idx = target.buildings.len();
        let mut id_to_target_idx = BTreeMap::new();
        for (local_idx, building) in transformed.placement.buildings.iter().enumerate() {
            let mut placement = building.placement.clone();
            placement.pos = add_pos(building.placement.pos)?;
            target.buildings.push(placement);
            id_to_target_idx.insert(building.id.as_str(), base_idx + local_idx);
        }
        for seg in &transformed.placement.belts {
            target.belts.push(shift_segment(seg, &add_pos)?);
        }
        for seg in &transformed.placement.pipes {
            target.pipes.push(shift_segment(seg, &add_pos)?);
        }
        for (from, to) in transformed.conduit_points() {
            target.conduits.push([add_pos(from)?, add_pos(to)?]);
        }

        if options.apply_stash {
            for stash in &transformed.requirements.stash {
                let &target_idx = id_to_target_idx
                    .get(stash.building.as_str())
                    .ok_or_else(|| BlueprintError::DanglingReference(stash.building.clone()))?;
                for (&item, &count) in &stash.items {
                    let entry = target.buildings[target_idx]
                        .initial_items
                        .entry(item)
                        .or_insert(0);
                    *entry = (*entry).max(count);
                }
            }
        }

        if options.apply_boundary {
            for boundary in &transformed.requirements.boundary {
                let &target_idx = id_to_target_idx
                    .get(boundary.building.as_str())
                    .ok_or_else(|| BlueprintError::DanglingReference(boundary.building.clone()))?;
                match boundary.flow {
                    BoundaryFlow::Input => target.buildings[target_idx].source = boundary.item,
                    BoundaryFlow::Output => target.buildings[target_idx].sink = true,
                }
            }
        }

        if options.apply_initial_stock {
            for (&item, &count) in &transformed.requirements.initial_stock {
                let entry = target.initial_warehouse.entry(item).or_insert(0);
                *entry = (*entry).max(count);
            }
        }

        if options.apply_core
            && let Some(core) = &transformed.requirements.core
        {
            target.buildings.push(BuildingPlacement {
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
                projections: Vec::new(),
                auto_clear: false,
                outputs: core.outputs.clone(),
                source: None,
                sink: false,
            });
        }

        Ok(())
    }

    /// 将蓝图原位落位到一座空白基地实体（偏移 `(0, 0)`、旋转 `0°`），只含摆放本体。
    pub fn to_factory(&self) -> Result<BaseFactory, BlueprintError> {
        let mut factory = BaseFactory::default();
        self.stamp(&mut factory, [0, 0], 0)?;
        Ok(factory)
    }

    /// 在摆放本体之上应用启动要求（箱内预装、对外接口、总仓库存、建议核心），供 CLI 测试与种子存档使用。
    ///
    /// 游戏内放置蓝图只用 `stamp` / `to_factory`，不会自动落实这些要求。
    pub fn to_test_factory(&self) -> Result<BaseFactory, BlueprintError> {
        let mut factory = BaseFactory::default();
        self.stamp_with_options(&mut factory, [0, 0], 0, StampOptions::with_requirements())?;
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
