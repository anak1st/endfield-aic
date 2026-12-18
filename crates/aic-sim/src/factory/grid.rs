//! 单座基地 2D 双层空间展开快照（地面层 + 高架管道层 + 供电覆盖与异常格标记）。
//!
//! 供终端预览、可视化导出及空间分析直接复用，避免消费方重复实现旋转与折线路径展开逻辑。

use std::collections::HashSet;

use aic_data::{BaseAreaDef, BuildingId, CATALOG, Direction};

use crate::error::SimError;
use crate::factory::geometry::{
    building_has_pipe_port, collect_power_ranges, expand_path, is_building_powered,
    is_building_unpowered, resolve_building_mode, rotate_footprint,
};
use crate::factory::schema::{BaseFactory, PathSegment, ValidationReport};
use crate::factory::validate::factory_validate;

/// 四方向连通位掩码常量：北 / 东 / 南 / 西。
pub const DIR_NORTH: u8 = 0b0001;
pub const DIR_EAST: u8 = 0b0010;
pub const DIR_SOUTH: u8 = 0b0100;
pub const DIR_WEST: u8 = 0b1000;

/// 将方向枚举转换为对应四向位掩码。
pub const fn dir_bit(dir: Direction) -> u8 {
    match dir {
        Direction::North => DIR_NORTH,
        Direction::East => DIR_EAST,
        Direction::South => DIR_SOUTH,
        Direction::West => DIR_WEST,
    }
}

/// 展开后的单个建筑实例空间元信息。
#[derive(Debug, Clone)]
pub struct GridBuilding {
    /// 该建筑在 `BaseFactory::buildings` 中的实例序号。
    pub index: usize,
    /// 建筑内部强类型标识。
    pub kind: BuildingId,
    /// 建筑左上角网格坐标 `[x, y]`。
    pub pos: [u16; 2],
    /// 旋转后实际占地宽度。
    pub width: u16,
    /// 旋转后实际占地高度。
    pub height: u16,
    /// 顺时针旋转角（0 / 90 / 180 / 270）。
    pub rot: u16,
    /// 是否处于手动关闭状态。
    pub disabled: bool,
    /// 是否因未落入供电覆盖区而断电。
    pub unpowered: bool,
    /// 当前运行模式下是否带有管道端口或属于暗管端点（用于高架管道层视图高亮两端设备）。
    pub has_pipe_port: bool,
}

/// 地面层单格内容。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroundCell {
    /// 地面建筑或地面 1×1 物流件占位。
    Building {
        /// 对应 `BaseGrid::buildings` 中的实例序号。
        index: usize,
        /// 建筑标识。
        kind: BuildingId,
    },
    /// 地面传送带路径格。
    Belt {
        /// 当前格四向连通位掩码（`DIR_NORTH | DIR_EAST | DIR_SOUTH | DIR_WEST`）。
        mask: u8,
        /// 本格来料方向（入口侧朝向）。
        dir_in: Direction,
        /// 本格出料方向（出口侧朝向）。
        dir_out: Direction,
    },
}

/// 高架管道层单格内容。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipeCell {
    /// 高架管道 1×1 物流件（分流/合流/桥接/准入口）。
    Fitting {
        /// 对应 `BaseGrid::buildings` 中的实例序号。
        index: usize,
        /// 管道物流件标识。
        kind: BuildingId,
    },
    /// 高架管道路径格。
    Pipe {
        /// 当前格四向连通位掩码（`DIR_NORTH | DIR_EAST | DIR_SOUTH | DIR_WEST`）。
        mask: u8,
        /// 本格来料方向（入口侧朝向）。
        dir_in: Direction,
        /// 本格出料方向（出口侧朝向）。
        dir_out: Direction,
    },
}

/// 单座基地 2D 双层空间展开快照。
#[derive(Debug, Clone)]
pub struct BaseGrid {
    /// 网格宽度（列数）。
    pub width: u16,
    /// 网格高度（行数）。
    pub height: u16,
    /// 全部已展开建筑实例列表。
    pub buildings: Vec<GridBuilding>,
    /// 地面层逐格内容（行优先索引 `y * width + x`）。
    pub ground: Vec<Option<GroundCell>>,
    /// 高架管道层逐格内容（行优先索引 `y * width + x`）。
    pub pipe: Vec<Option<PipeCell>>,
    /// 逐格有效供电覆盖标记（行优先索引 `y * width + x`）。
    pub power_covered: Vec<bool>,
    /// 存在碰撞、跨层冲突或未供电异常的网格坐标集合。
    pub error_cells: HashSet<(u16, u16)>,
    /// 基地内部暗管配对端点列表：`[入口坐标, 出口坐标]`。
    pub conduits: Vec<[[u16; 2]; 2]>,
}

impl BaseGrid {
    /// 将基地实体工厂展开为指定基地尺寸下的双层 2D 空间快照。
    pub fn from_base(base: &BaseAreaDef, factory: &BaseFactory) -> Result<Self, SimError> {
        Self::build(base.zone, base.width, base.height, factory)
    }

    /// 按自定义画布尺寸展开任意基地实体（支持独立预览不绑定基地的局部选区）。
    pub fn build(
        zone: &str,
        width: u16,
        height: u16,
        factory: &BaseFactory,
    ) -> Result<Self, SimError> {
        let total = usize::from(width) * usize::from(height);
        let mut ground = vec![None; total];
        let mut pipe = vec![None; total];
        let mut power_covered = vec![false; total];
        let mut error_cells = HashSet::new();
        let mut buildings = Vec::with_capacity(factory.buildings.len());

        // 1. 填充有效供电覆盖区域。
        let power_ranges = collect_power_ranges(factory);
        for &(rect, _) in &power_ranges {
            let (rx, ry, rw, rh) = rect;
            let x_start = rx.max(0) as u16;
            let y_start = ry.max(0) as u16;
            let x_end = (rx + rw).min(i32::from(width)).max(0) as u16;
            let y_end = (ry + rh).min(i32::from(height)).max(0) as u16;
            for y in y_start..y_end {
                for x in x_start..x_end {
                    power_covered[cell_index(width, x, y)] = true;
                }
            }
        }

        // 2. 逐建筑展开双层占位并记录供电异常与同层碰撞格。
        for (index, b) in factory.buildings.iter().enumerate() {
            if !matches!(b.rot, 0 | 90 | 180 | 270) {
                return Err(SimError::InvalidRotation {
                    zone: zone.to_string(),
                    building: b.kind,
                    x: b.pos[0],
                    y: b.pos[1],
                    rot: b.rot,
                });
            }
            let mode = resolve_building_mode(zone, b)?;
            let def = CATALOG.building(b.kind);
            let (fw, fh) = rotate_footprint(def.width as u16, def.height as u16, b.rot);
            let is_pipe_fitting = def.is_pipe_layer();
            let has_pipe_port = building_has_pipe_port(def, mode);
            let powered = is_building_powered(&power_ranges, b.pos, fw, fh);
            let unpowered = is_building_unpowered(b, def, &power_ranges, powered);

            buildings.push(GridBuilding {
                index,
                kind: b.kind,
                pos: b.pos,
                width: fw,
                height: fh,
                rot: b.rot,
                disabled: b.disabled,
                unpowered,
                has_pipe_port,
            });

            let [x0, y0] = b.pos;
            for dy in 0..fh {
                for dx in 0..fw {
                    let x = x0.saturating_add(dx);
                    let y = y0.saturating_add(dy);
                    if x >= width || y >= height {
                        continue;
                    }
                    let idx = cell_index(width, x, y);
                    if is_pipe_fitting {
                        if pipe[idx].is_some() {
                            error_cells.insert((x, y));
                        }
                        pipe[idx] = Some(PipeCell::Fitting {
                            index,
                            kind: b.kind,
                        });
                    } else {
                        if ground[idx].is_some() || unpowered {
                            error_cells.insert((x, y));
                        }
                        ground[idx] = Some(GroundCell::Building {
                            index,
                            kind: b.kind,
                        });
                    }
                }
            }
        }

        // 3. 展开地面传送带与高架管道路径格及四向连通掩码。
        rasterize_paths(
            zone,
            "传送带",
            width,
            height,
            &factory.belts,
            |idx, x, y, mask, dir_in, dir_out, errs| {
                if ground[idx].is_some() {
                    errs.insert((x, y));
                }
                ground[idx] = Some(GroundCell::Belt {
                    mask,
                    dir_in,
                    dir_out,
                });
            },
            &mut error_cells,
        )?;
        rasterize_paths(
            zone,
            "管道",
            width,
            height,
            &factory.pipes,
            |idx, x, y, mask, dir_in, dir_out, errs| {
                if pipe[idx].is_some() {
                    errs.insert((x, y));
                }
                pipe[idx] = Some(PipeCell::Pipe {
                    mask,
                    dir_in,
                    dir_out,
                });
            },
            &mut error_cells,
        )?;

        // 4. 标记高架管道层与地面占用的高度范围碰撞格：同格高度范围有交集即冲突。
        for y in 0..height {
            for x in 0..width {
                let idx = cell_index(width, x, y);
                let Some(pipe_cell) = pipe[idx] else {
                    continue;
                };
                let Some(ground_cell) = ground[idx] else {
                    continue;
                };
                let pipe_def = match pipe_cell {
                    PipeCell::Pipe { .. } => CATALOG.building(BuildingId::Pipe),
                    PipeCell::Fitting { kind, .. } => CATALOG.building(kind),
                };
                let ground_def = match ground_cell {
                    GroundCell::Belt { .. } => CATALOG.building(BuildingId::Belt),
                    GroundCell::Building { kind, .. } => CATALOG.building(kind),
                };
                if pipe_def.collides_with(ground_def) {
                    error_cells.insert((x, y));
                }
            }
        }

        Ok(Self {
            width,
            height,
            buildings,
            ground,
            pipe,
            power_covered,
            error_cells,
            conduits: factory.conduits.clone(),
        })
    }

    /// 读取指定坐标的地面层内容（越界返回 `None`）。
    pub fn ground_at(&self, x: u16, y: u16) -> Option<GroundCell> {
        if x < self.width && y < self.height {
            self.ground[cell_index(self.width, x, y)]
        } else {
            None
        }
    }

    /// 读取指定坐标的高架管道层内容（越界返回 `None`）。
    pub fn pipe_at(&self, x: u16, y: u16) -> Option<PipeCell> {
        if x < self.width && y < self.height {
            self.pipe[cell_index(self.width, x, y)]
        } else {
            None
        }
    }

    /// 判断指定坐标是否处于有效供电覆盖范围内。
    pub fn is_powered(&self, x: u16, y: u16) -> bool {
        x < self.width && y < self.height && self.power_covered[cell_index(self.width, x, y)]
    }

    /// 判断指定坐标是否被标记为异常冲突格。
    pub fn has_error(&self, x: u16, y: u16) -> bool {
        self.error_cells.contains(&(x, y))
    }
}

/// 联合产出单座基地的 2D 双层空间快照与静态校验报告（复用同源几何与供电判定规则）。
pub fn factory_inspect(
    base: &BaseAreaDef,
    factory: &BaseFactory,
) -> Result<(BaseGrid, ValidationReport), SimError> {
    let report = factory_validate(base, factory)?;
    let grid = BaseGrid::from_base(base, factory)?;
    Ok((grid, report))
}

/// 将二维坐标 `(x, y)` 转为行优先一维数组下标。
#[inline]
const fn cell_index(width: u16, x: u16, y: u16) -> usize {
    (y as usize) * (width as usize) + (x as usize)
}

/// 计算相邻两格从 `from` 指向 `to` 的正交方向。
fn step_direction(from: [u16; 2], to: [u16; 2]) -> Direction {
    if to[0] > from[0] {
        Direction::East
    } else if to[0] < from[0] {
        Direction::West
    } else if to[1] > from[1] {
        Direction::South
    } else {
        Direction::North
    }
}

/// 展开折线路径数组并计算每格的四向连通位掩码与进出方向。
fn rasterize_paths<F>(
    zone: &str,
    label: &'static str,
    width: u16,
    height: u16,
    segments: &[PathSegment],
    mut put: F,
    error_cells: &mut HashSet<(u16, u16)>,
) -> Result<(), SimError>
where
    F: FnMut(usize, u16, u16, u8, Direction, Direction, &mut HashSet<(u16, u16)>),
{
    for (seg_idx, seg) in segments.iter().enumerate() {
        let cells = expand_path(zone, label, seg_idx, &seg.pts)?;
        let len = cells.len();
        for (i, &[x, y]) in cells.iter().enumerate() {
            if x >= width || y >= height {
                continue;
            }
            let dir_in = if i == 0 {
                seg.dir_in
            } else {
                step_direction([x, y], cells[i - 1])
            };
            let dir_out = if i + 1 == len {
                seg.dir_out
            } else {
                step_direction([x, y], cells[i + 1])
            };
            let mask = dir_bit(dir_in) | dir_bit(dir_out);
            let idx = cell_index(width, x, y);
            put(idx, x, y, mask, dir_in, dir_out, error_cells);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::factory::BuildingPlacement;
    use aic_data::RegionId;

    /// 校验双层空间快照能准确展开建筑实例、传送带拐角掩码及供电覆盖区。
    #[test]
    fn base_grid_expands_buildings_belts_and_power() {
        let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();
        let factory = BaseFactory {
            buildings: vec![BuildingPlacement {
                kind: BuildingId::RelayTower,
                pos: [5, 5],
                rot: 0,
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
            }],
            belts: vec![PathSegment {
                dir_in: Direction::West,
                dir_out: Direction::South,
                pts: vec![[1, 1], [3, 1], [3, 3]],
            }],
            ..BaseFactory::default()
        };

        let grid = BaseGrid::from_base(base, &factory).expect("展开空间快照不应失败");
        assert_eq!(grid.width, base.width);
        assert_eq!(grid.height, base.height);
        assert!(matches!(
            grid.ground_at(5, 5),
            Some(GroundCell::Building {
                index: 0,
                kind: BuildingId::RelayTower
            })
        ));
        assert_eq!(
            grid.ground_at(3, 1),
            Some(GroundCell::Belt {
                mask: DIR_WEST | DIR_SOUTH,
                dir_in: Direction::West,
                dir_out: Direction::South,
            })
        );
        assert!(grid.is_powered(5, 5));
        assert!(grid.error_cells.is_empty());
    }
}
