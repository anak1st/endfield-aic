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

impl Blueprint {
    /// 将蓝图按指定旋转角与左上角偏移粘贴落位到目标基地实景中（支持多张蓝图叠加拼装）。
    ///
    /// 只写入摆放本体；`info` 与 `requirements` 不参与落位。
    /// - 当 `rot == 0` 且 `offset == [0, 0]` 时，直接保留原蓝图坐标写入目标基地；
    /// - 当存在旋转或非零偏移时，先按自身包围盒旋转归一化后再平移至 `offset`。
    pub fn stamp(
        &self,
        target: &mut BaseFactory,
        offset: [u16; 2],
        rot: u16,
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

        for building in &transformed.placement.buildings {
            let mut placement = building.placement.clone();
            placement.pos = add_pos(building.placement.pos)?;
            target.buildings.push(placement);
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

        Ok(())
    }

    /// 将蓝图原位落位到一座空白基地实体（偏移 `(0, 0)`、旋转 `0°`），只含摆放本体。
    pub fn to_factory(&self) -> Result<BaseFactory, BlueprintError> {
        let mut factory = BaseFactory::default();
        self.stamp(&mut factory, [0, 0], 0)?;
        Ok(factory)
    }

    /// 在摆放本体之上应用启动要求（箱内预装、对外接口、总仓库存），供 CLI 测试与种子存档使用。
    ///
    /// 游戏内放置蓝图只用 `to_factory`，不会自动落实这些要求。
    pub fn to_test_factory(&self) -> Result<BaseFactory, BlueprintError> {
        let mut factory = self.to_factory()?;
        self.apply_requirements(&mut factory)?;
        Ok(factory)
    }

    /// 把 requirements 写入已按本蓝图顺序展开的空白工厂。
    fn apply_requirements(&self, factory: &mut BaseFactory) -> Result<(), BlueprintError> {
        let index_of = |id: &str| {
            self.placement
                .buildings
                .iter()
                .position(|building| building.id == id)
                .ok_or_else(|| BlueprintError::DanglingReference(id.to_string()))
        };

        for stash in &self.requirements.stash {
            let index = index_of(&stash.building)?;
            for (&item, &count) in &stash.items {
                let entry = factory.buildings[index]
                    .initial_items
                    .entry(item)
                    .or_insert(0);
                *entry = (*entry).max(count);
            }
        }

        for boundary in &self.requirements.boundary {
            let index = index_of(&boundary.building)?;
            match boundary.flow {
                BoundaryFlow::Input => factory.buildings[index].source = boundary.item,
                BoundaryFlow::Output => factory.buildings[index].sink = true,
            }
        }

        for (&item, &count) in &self.requirements.initial_stock {
            let entry = factory.initial_warehouse.entry(item).or_insert(0);
            *entry = (*entry).max(count);
        }

        if let Some(core) = &self.requirements.core {
            factory.buildings.push(BuildingPlacement {
                kind: core.kind,
                pos: core.pos,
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
