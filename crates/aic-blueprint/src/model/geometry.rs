//! 蓝图几何：包围盒、归一化、整体旋转与 BOM。

use std::collections::BTreeMap;

use aic_data::{BuildingId, CATALOG};
use aic_sim::factory::{PathSegment, rotate_footprint, rotate_point};

use super::{Blueprint, BlueprintBounds, BlueprintBuilding, Placement};
use crate::error::BlueprintError;

impl Blueprint {
    /// 按 id 查找建筑。
    pub fn building(&self, id: &str) -> Option<&BlueprintBuilding> {
        self.placement.buildings.iter().find(|b| b.id == id)
    }

    /// 按 id 查找建筑坐标（锚点，即左上角）。
    pub fn building_position(&self, id: &str) -> Option<[u16; 2]> {
        self.building(id).map(|b| b.placement.pos)
    }

    /// 逐条暗管配对解析为坐标。
    pub fn conduit_points(&self) -> impl Iterator<Item = ([u16; 2], [u16; 2])> + '_ {
        self.placement.conduits.iter().filter_map(|[from, to]| {
            Some((self.building_position(from)?, self.building_position(to)?))
        })
    }

    /// 计算蓝图内所有建筑占地、路径拐点与暗管端点的最小包围盒。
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

        for b in &self.placement.buildings {
            let def = CATALOG.building(b.placement.kind);
            let (fw, fh) =
                rotate_footprint(u16::from(def.width), u16::from(def.height), b.placement.rot);
            include_rect(b.placement.pos[0], b.placement.pos[1], fw, fh);
        }
        for seg in self
            .placement
            .belts
            .iter()
            .chain(self.placement.pipes.iter())
        {
            for &[x, y] in &seg.pts {
                include_rect(x, y, 1, 1);
            }
        }
        for (from, to) in self.conduit_points() {
            include_rect(from[0], from[1], 1, 1);
            include_rect(to[0], to[1], 1, 1);
        }
        if let Some(core) = &self.requirements.core {
            let def = CATALOG.building(core.kind);
            let (fw, fh) = rotate_footprint(u16::from(def.width), u16::from(def.height), core.rot);
            include_rect(core.pos[0], core.pos[1], fw, fh);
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

    /// 将蓝图左上角平移归零至 `(0, 0)`，产出归一化后的相对坐标蓝图。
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
            placement: Placement {
                buildings: self
                    .placement
                    .buildings
                    .iter()
                    .map(|item| {
                        let mut cloned = item.clone();
                        cloned.placement.pos =
                            [item.placement.pos[0] - dx, item.placement.pos[1] - dy];
                        cloned
                    })
                    .collect(),
                belts: shift_segments(&self.placement.belts, dx, dy),
                pipes: shift_segments(&self.placement.pipes, dx, dy),
                conduits: self.placement.conduits.clone(),
            },
            info: self.info.clone(),
            requirements,
        }
    }

    /// 围绕归一化后的自身包围盒顺时针整体旋转 `rot` 度（仅支持 `0 / 90 / 180 / 270`）。
    pub fn rotate_cw(&self, rot: u16) -> Result<Self, BlueprintError> {
        if !matches!(rot, 0 | 90 | 180 | 270) {
            return Err(BlueprintError::InvalidRotation(rot));
        }
        let norm = self.normalize();
        let bounds = norm.bounds();
        let (bw, bh) = (bounds.width, bounds.height);

        let buildings = norm
            .placement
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
                let [x, y] = item.placement.pos;
                let (nx, ny) = match rot {
                    0 => (x, y),
                    90 => (bh - (y + fh), x),
                    180 => (bw - (x + fw), bh - (y + fh)),
                    270 => (y, bw - (x + fw)),
                    _ => unreachable!("rot 已提前校验"),
                };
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

        let mut requirements = norm.requirements;
        if let Some(core) = &mut requirements.core {
            let def = CATALOG.building(core.kind);
            let (fw, fh) = rotate_footprint(u16::from(def.width), u16::from(def.height), core.rot);
            let [x, y] = core.pos;
            let (nx, ny) = match rot {
                0 => (x, y),
                90 => (bh - (y + fh), x),
                180 => (bw - (x + fw), bh - (y + fh)),
                270 => (y, bw - (x + fw)),
                _ => unreachable!("rot 已提前校验"),
            };
            core.pos = [nx, ny];
            core.rot = (core.rot + rot) % 360;
        }

        Ok(Self {
            placement: Placement {
                buildings,
                belts: norm.placement.belts.iter().map(rotate_seg).collect(),
                pipes: norm.placement.pipes.iter().map(rotate_seg).collect(),
                conduits: norm.placement.conduits,
            },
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
