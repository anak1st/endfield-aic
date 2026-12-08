//! 蓝图与基地实体工厂（`BaseFactory`）之间的插件操作：落位粘贴（`stamp`）与框选提取（`capture`）。

use aic_data::CATALOG;
use aic_sim::factory::{BaseFactory, PathSegment, rotate_footprint};

use crate::error::BlueprintError;
use crate::schema::Blueprint;

impl Blueprint {
    /// 将蓝图按指定旋转角与左上角偏移粘贴落位到目标基地实景中（支持多张蓝图叠加拼装）。
    ///
    /// - 当 `rot == 0` 且 `offset == [0, 0]` 时，直接保留原蓝图坐标写入目标基地，适合整基地蓝图原位落位；
    /// - 当存在旋转或非零偏移时，先按自身包围盒旋转归一化后再平移至 `offset`。
    pub fn stamp(
        &self,
        target: &mut BaseFactory,
        offset: [u16; 2],
        rot: u16,
    ) -> Result<(), BlueprintError> {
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

        for b in &transformed.buildings {
            let mut placed = b.clone();
            placed.pos = add_pos(b.pos)?;
            target.buildings.push(placed);
        }
        for seg in &transformed.belts {
            let mut pts = Vec::with_capacity(seg.pts.len());
            for &p in &seg.pts {
                pts.push(add_pos(p)?);
            }
            target.belts.push(PathSegment {
                dir_in: seg.dir_in,
                dir_out: seg.dir_out,
                pts,
            });
        }
        for seg in &transformed.pipes {
            let mut pts = Vec::with_capacity(seg.pts.len());
            for &p in &seg.pts {
                pts.push(add_pos(p)?);
            }
            target.pipes.push(PathSegment {
                dir_in: seg.dir_in,
                dir_out: seg.dir_out,
                pts,
            });
        }
        for &[from, to] in &transformed.conduits {
            target.conduits.push([add_pos(from)?, add_pos(to)?]);
        }
        for (&item, &count) in &transformed.initial_warehouse {
            let entry = target.initial_warehouse.entry(item).or_insert(0);
            *entry = (*entry).max(count);
        }

        Ok(())
    }

    /// 快捷方式：将蓝图原位落位到一座空白基地实体（偏移 `(0, 0)`、旋转 `0°`）。
    pub fn to_factory(&self) -> BaseFactory {
        let mut factory = BaseFactory::default();
        self.stamp(&mut factory, [0, 0], 0)
            .expect("零偏移零旋转落位不应溢出");
        factory
    }

    /// 从基地实体中框选矩形区域 `[x, y, width, height]`，提取完全落入框内的设施并归一化为相对坐标蓝图。
    pub fn capture(factory: &BaseFactory, rect: [u16; 4]) -> Self {
        let [rx, ry, rw, rh] = rect;
        if rw == 0 || rh == 0 {
            return Self::default();
        }
        let rx_end = rx.saturating_add(rw);
        let ry_end = ry.saturating_add(rh);

        let contains_point = |p: [u16; 2]| p[0] >= rx && p[0] < rx_end && p[1] >= ry && p[1] < ry_end;
        let contains_rect = |pos: [u16; 2], fw: u16, fh: u16| {
            pos[0] >= rx
                && pos[1] >= ry
                && pos[0].saturating_add(fw) <= rx_end
                && pos[1].saturating_add(fh) <= ry_end
        };

        let buildings = factory
            .buildings
            .iter()
            .filter(|b| {
                let def = CATALOG.building(b.kind);
                let (fw, fh) = rotate_footprint(def.width as u16, def.height as u16, b.rot);
                contains_rect(b.pos, fw, fh)
            })
            .cloned()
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

        let conduits = factory
            .conduits
            .iter()
            .copied()
            .filter(|&[a, b]| contains_point(a) && contains_point(b))
            .collect();

        Self {
            buildings,
            belts,
            pipes,
            conduits,
            initial_warehouse: Default::default(),
        }
        .normalize()
    }

    /// 将整座基地实景提取保存为一张完整蓝图。
    pub fn from_factory(factory: &BaseFactory) -> Self {
        Self {
            buildings: factory.buildings.clone(),
            belts: factory.belts.clone(),
            pipes: factory.pipes.clone(),
            conduits: factory.conduits.clone(),
            initial_warehouse: factory.initial_warehouse.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aic_data::{BuildingId, Direction, RegionId};
    use aic_sim::factory::{BuildingPlacement, factory_validate};

    fn simple_placement(kind: BuildingId, pos: [u16; 2], rot: u16) -> BuildingPlacement {
        BuildingPlacement {
            kind,
            pos,
            rot,
            mode: None,
            item: None,
            rate: None,
            limit: None,
            disabled: false,
            storage_mode: false,
            initial_items: Default::default(),
            projections: Vec::new(),
            auto_clear: false,
            outputs: Default::default(),
            source: None,
            sink: false,
        }
    }

    /// 校验包含非对称建筑、拐角传送带与暗管的蓝图连续旋转 4 次 90° 后严格还原。
    #[test]
    fn rotate_cw_four_times_restores_blueprint_exactly() {
        let original = Blueprint {
            buildings: vec![
                simple_placement(BuildingId::RefiningUnit, [2, 3], 0),
                simple_placement(BuildingId::ConduitInlet, [8, 3], 90),
                simple_placement(BuildingId::ConduitOutlet, [8, 7], 270),
            ],
            belts: vec![PathSegment {
                dir_in: Direction::West,
                dir_out: Direction::South,
                pts: vec![[5, 4], [7, 4], [7, 6]],
            }],
            pipes: Vec::new(),
            conduits: vec![[[8, 3], [8, 7]]],
            initial_warehouse: Default::default(),
        }
        .normalize();

        let mut cur = original.clone();
        for _ in 0..4 {
            cur = cur.rotate_cw(90).expect("90° 顺时针旋转不应失败");
        }

        assert_eq!(cur.bounds(), original.bounds());
        assert_eq!(cur.buildings.len(), original.buildings.len());
        for (a, b) in cur.buildings.iter().zip(&original.buildings) {
            assert_eq!(a.kind, b.kind);
            assert_eq!(a.pos, b.pos);
            assert_eq!(a.rot, b.rot);
        }
        assert_eq!(cur.belts[0].dir_in, original.belts[0].dir_in);
        assert_eq!(cur.belts[0].dir_out, original.belts[0].dir_out);
        assert_eq!(cur.belts[0].pts, original.belts[0].pts);
        assert_eq!(cur.conduits, original.conduits);
    }

    /// 校验从基地实景框选截取蓝图后，可平移旋转多次落位到新基地并通过静态校验。
    #[test]
    fn capture_from_factory_and_stamp_twice_passes_validation() {
        let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();
        let mut source_factory = BaseFactory::default();
        source_factory
            .buildings
            .push(simple_placement(BuildingId::RelayTower, [10, 10], 0));
        source_factory
            .buildings
            .push(simple_placement(BuildingId::RefiningUnit, [13, 10], 0));
        // 框外的干扰建筑，不应被 capture 收录
        source_factory
            .buildings
            .push(simple_placement(BuildingId::ShreddingUnit, [35, 35], 0));

        let snippet = Blueprint::capture(&source_factory, [10, 10, 10, 10]);
        assert_eq!(snippet.buildings.len(), 2);
        assert_eq!(snippet.bounds().min_x, 0);
        assert_eq!(snippet.bounds().min_y, 0);

        let mut target = BaseFactory::default();
        snippet
            .stamp(&mut target, [4, 4], 0)
            .expect("第一次原向落位应成功");
        snippet
            .stamp(&mut target, [20, 4], 90)
            .expect("第二次旋转 90° 落位应成功");
        assert_eq!(target.buildings.len(), 4);

        let report = factory_validate(base, &target).expect("静态校验不应返回结构性错误");
        assert!(
            report.is_valid(),
            "双份蓝图拼装后的基地应通过静态校验：{:?}",
            report.errors
        );
    }
}
