//! 蓝图几何：包围盒、归一化、整体旋转与 BOM。

use std::collections::BTreeMap;

use aic_data::{BuildingId, CATALOG};
use aic_sim::factory::{PathSegment, rotate_footprint, rotate_point, rotate_rect};

use super::{Blueprint, BlueprintBounds, BlueprintBuilding, Placement};
use crate::error::BlueprintError;

impl Placement {
    /// 按 id 查找摆放建筑。
    pub fn building(&self, id: &str) -> Option<&BlueprintBuilding> {
        self.buildings.iter().find(|b| b.id == id)
    }

    /// 按 id 查找摆放建筑左上角坐标。
    pub fn building_position(&self, id: &str) -> Option<[u16; 2]> {
        self.building(id).map(|b| b.placement.pos)
    }

    /// 逐条暗管配对解析为坐标。
    pub fn conduit_points(&self) -> impl Iterator<Item = ([u16; 2], [u16; 2])> + '_ {
        self.conduits.iter().filter_map(|[from, to]| {
            Some((self.building_position(from)?, self.building_position(to)?))
        })
    }

    /// 仅按摆放本体（建筑、路径拐点与暗管端点）计算最小包围盒，不受 `requirements.core` 影响。
    pub fn bounds(&self) -> BlueprintBounds {
        let mut min_x = u16::MAX;
        let mut min_y = u16::MAX;
        let mut max_x_excl = 0u16;
        let mut max_y_excl = 0u16;

        let mut include_rect = |x: u16, y: u16, w: u16, h: u16| {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x_excl = max_x_excl.max(x.saturating_add(w));
            max_y_excl = max_y_excl.max(y.saturating_add(h));
        };

        for b in &self.buildings {
            let def = CATALOG.building(b.placement.kind);
            let (fw, fh) =
                rotate_footprint(u16::from(def.width), u16::from(def.height), b.placement.rot);
            include_rect(b.placement.pos[0], b.placement.pos[1], fw, fh);
        }
        for seg in self.belts.iter().chain(self.pipes.iter()) {
            for &[x, y] in &seg.pts {
                include_rect(x, y, 1, 1);
            }
        }
        for (from, to) in self.conduit_points() {
            include_rect(from[0], from[1], 1, 1);
            include_rect(to[0], to[1], 1, 1);
        }

        if min_x == u16::MAX {
            BlueprintBounds::default()
        } else {
            BlueprintBounds {
                min_x,
                min_y,
                width: max_x_excl.saturating_sub(min_x),
                height: max_y_excl.saturating_sub(min_y),
            }
        }
    }

    /// 仅将摆放本体平移归零至 `(0, 0)`。
    pub fn normalize(&self) -> Self {
        let b = self.bounds();
        if b.is_empty() || (b.min_x == 0 && b.min_y == 0) {
            return self.clone();
        }
        self.shift_origin(b.min_x, b.min_y)
    }

    /// 仅围绕摆放本体归一化后的包围盒顺时针整体旋转 `rot` 度（仅支持 `0 / 90 / 180 / 270`）。
    pub fn rotate_cw(&self, rot: u16) -> Result<Self, BlueprintError> {
        if !matches!(rot, 0 | 90 | 180 | 270) {
            return Err(BlueprintError::InvalidRotation(rot));
        }
        let norm = self.normalize();
        let bounds = norm.bounds();
        Ok(norm.rotate_within_box(bounds.width, bounds.height, rot))
    }

    /// 将摆放本体坐标统一减去 `(dx, dy)`。
    fn shift_origin(&self, dx: u16, dy: u16) -> Self {
        Self {
            buildings: self
                .buildings
                .iter()
                .map(|item| {
                    let mut cloned = item.clone();
                    cloned.placement.pos = [item.placement.pos[0] - dx, item.placement.pos[1] - dy];
                    cloned
                })
                .collect(),
            belts: shift_segments(&self.belts, dx, dy),
            pipes: shift_segments(&self.pipes, dx, dy),
            conduits: self.conduits.clone(),
        }
    }

    /// 在给定包围盒尺寸 `(bw, bh)` 内顺时针旋转全部摆放本体。
    fn rotate_within_box(&self, bw: u16, bh: u16, rot: u16) -> Self {
        let buildings = self
            .buildings
            .iter()
            .map(|item| {
                let mut placed = item.clone();
                let def = CATALOG.building(item.placement.kind);
                let (fw, fh) = rotate_footprint(
                    u16::from(def.width),
                    u16::from(def.height),
                    item.placement.rot,
                );
                let [nx, ny] = rotate_anchor(item.placement.pos, fw, fh, bw, bh, rot);
                placed.placement.pos = [nx, ny];
                placed.placement.rot = (item.placement.rot + rot) % 360;
                placed
            })
            .collect();

        let rotate_seg = |seg: &PathSegment| PathSegment {
            dir_in: seg.dir_in.rotate_cw(rot),
            dir_out: seg.dir_out.rotate_cw(rot),
            pts: seg
                .pts
                .iter()
                .map(|&[x, y]| {
                    let (rx, ry) = rotate_point(x, y, bw, bh, rot);
                    [rx, ry]
                })
                .collect(),
        };

        Self {
            buildings,
            belts: self.belts.iter().map(rotate_seg).collect(),
            pipes: self.pipes.iter().map(rotate_seg).collect(),
            conduits: self.conduits.clone(),
        }
    }
}

impl Blueprint {
    /// 按 id 查找建筑。
    pub fn building(&self, id: &str) -> Option<&BlueprintBuilding> {
        self.placement.building(id)
    }

    /// 按 id 查找建筑坐标（锚点，即左上角）。
    pub fn building_position(&self, id: &str) -> Option<[u16; 2]> {
        self.placement.building_position(id)
    }

    /// 逐条暗管配对解析为坐标。
    pub fn conduit_points(&self) -> impl Iterator<Item = ([u16; 2], [u16; 2])> + '_ {
        self.placement.conduit_points()
    }

    /// 仅按摆放本体计算最小包围盒，不计入推荐协议核心。
    pub fn placement_bounds(&self) -> BlueprintBounds {
        self.placement.bounds()
    }

    /// 计算蓝图（含推荐协议核心）的整体最小包围盒。
    pub fn bounds(&self) -> BlueprintBounds {
        let base = self.placement.bounds();
        let Some(core) = &self.requirements.core else {
            return base;
        };
        let def = CATALOG.building(core.kind);
        let (fw, fh) = rotate_footprint(u16::from(def.width), u16::from(def.height), core.rot);
        let core_max_x = core.pos[0].saturating_add(fw);
        let core_max_y = core.pos[1].saturating_add(fh);
        if base.is_empty() {
            return BlueprintBounds {
                min_x: core.pos[0],
                min_y: core.pos[1],
                width: fw,
                height: fh,
            };
        }
        let min_x = base.min_x.min(core.pos[0]);
        let min_y = base.min_y.min(core.pos[1]);
        let max_x_excl = base.min_x.saturating_add(base.width).max(core_max_x);
        let max_y_excl = base.min_y.saturating_add(base.height).max(core_max_y);
        BlueprintBounds {
            min_x,
            min_y,
            width: max_x_excl.saturating_sub(min_x),
            height: max_y_excl.saturating_sub(min_y),
        }
    }

    /// 将蓝图（含推荐协议核心）左上角平移归零至 `(0, 0)`，产出归一化后的相对坐标蓝图。
    pub fn normalize(&self) -> Self {
        let b = self.bounds();
        if b.is_empty() || (b.min_x == 0 && b.min_y == 0) {
            return self.clone();
        }
        let dx = b.min_x;
        let dy = b.min_y;
        let mut requirements = self.requirements.clone();
        if let Some(core) = &mut requirements.core {
            core.pos = [core.pos[0] - dx, core.pos[1] - dy];
        }
        Self {
            placement: self.placement.shift_origin(dx, dy),
            info: self.info.clone(),
            requirements,
        }
    }

    /// 围绕归一化后的整体包围盒（含推荐协议核心）顺时针整体旋转 `rot` 度（仅支持 `0 / 90 / 180 / 270`）。
    pub fn rotate_cw(&self, rot: u16) -> Result<Self, BlueprintError> {
        if !matches!(rot, 0 | 90 | 180 | 270) {
            return Err(BlueprintError::InvalidRotation(rot));
        }
        let norm = self.normalize();
        let bounds = norm.bounds();
        let (bw, bh) = (bounds.width, bounds.height);

        let mut requirements = norm.requirements;
        if let Some(core) = &mut requirements.core {
            let def = CATALOG.building(core.kind);
            let (fw, fh) = rotate_footprint(u16::from(def.width), u16::from(def.height), core.rot);
            let [nx, ny] = rotate_anchor(core.pos, fw, fh, bw, bh, rot);
            core.pos = [nx, ny];
            core.rot = (core.rot + rot) % 360;
        }

        Ok(Self {
            placement: norm.placement.rotate_within_box(bw, bh, rot),
            info: norm.info,
            requirements,
        })
    }

    /// 汇总蓝图内按建筑类型统计的材料清单（BOM，不含纯路径格）。
    pub fn bom(&self) -> BTreeMap<BuildingId, u32> {
        let mut counts = BTreeMap::new();
        for b in &self.placement.buildings {
            *counts.entry(b.placement.kind).or_insert(0) += 1;
        }
        counts
    }
}

/// 将建筑左上角按蓝图包围盒尺寸旋转，返回旋转后的左上角。
fn rotate_anchor(pos: [u16; 2], fw: u16, fh: u16, bw: u16, bh: u16, rot: u16) -> [u16; 2] {
    let (x, y, _, _) = rotate_rect(
        i32::from(pos[0]),
        i32::from(pos[1]),
        i32::from(fw),
        i32::from(fh),
        i32::from(bw),
        i32::from(bh),
        rot,
    );
    [
        u16::try_from(x).expect("旋转后的蓝图横坐标必须在 u16 范围内"),
        u16::try_from(y).expect("旋转后的蓝图纵坐标必须在 u16 范围内"),
    ]
}

/// 将路径段拐点坐标统一减去 `(dx, dy)` 偏移。
fn shift_segments(segments: &[PathSegment], dx: u16, dy: u16) -> Vec<PathSegment> {
    segments
        .iter()
        .map(|seg| PathSegment {
            dir_in: seg.dir_in,
            dir_out: seg.dir_out,
            pts: seg.pts.iter().map(|&[x, y]| [x - dx, y - dy]).collect(),
        })
        .collect()
}
