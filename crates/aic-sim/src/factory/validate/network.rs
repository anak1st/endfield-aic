//! 路径层端口对接、暗管配对端点与基地仓库存取线连通性校验。

use std::collections::{BTreeMap, HashMap, HashSet};

use aic_data::{
    BaseAreaDef, BuildingId, CATALOG, ConduitFlow, Direction, WarehouseBusSpec, WarehouseRole,
};

use crate::error::SimError;
use crate::factory::geometry::{expand_path, rotate_footprint};
use crate::factory::schema::{BaseFactory, IssueCode, PathSegment};

use super::{CellOccupancyGrid, IssueSink, PortPresenceMap, try_place_cell};

/// 单个路径层校验上下文（地面传送带层或高架管道层）。
pub(super) struct PathLayerSpec<'a> {
    /// 所属基地 `zone`。
    pub(super) zone: &'a str,
    /// 中文通道名称（用于报错与告警文案）。
    pub(super) label: &'static str,
    /// 路径格对应的原型建筑标识（`Belt` 或 `Pipe`）。
    pub(super) tile_kind: BuildingId,
    /// 基地网格宽度。
    pub(super) base_width: u16,
    /// 基地网格高度。
    pub(super) base_height: u16,
}

/// 统一校验传送带或高架管道路径段的越界、高度区间碰撞与端点对接情况（支持路径段之间首尾直连）。
pub(super) fn validate_path_layer(
    spec: PathLayerSpec<'_>,
    segments: &[PathSegment],
    grid: &mut CellOccupancyGrid,
    ports: &mut PortPresenceMap,
    issues: &mut IssueSink,
) -> Result<usize, SimError> {
    let mut total_cells = 0usize;
    let mut expanded_segments = Vec::with_capacity(segments.len());

    // 1. 展开全部折线、检查越界与高度区间碰撞，并登记各路径段首尾端点以支持路径段首尾互认。
    for (idx, seg) in segments.iter().enumerate() {
        let cells = expand_path(spec.zone, spec.label, idx, &seg.pts)?;
        total_cells += cells.len();
        let subject = format!("第 {idx} 条{}", spec.label);
        for &[cx, cy] in &cells {
            if cx >= spec.base_width || cy >= spec.base_height {
                issues.error(
                    IssueCode::Boundary,
                    &[[cx, cy]],
                    format!("第 {idx} 条{}格 ({cx},{cy}) 超出基地边界", spec.label),
                );
                continue;
            }
            try_place_cell(grid, (cx, cy), spec.tile_kind, [cx, cy], &subject, issues);
        }
        let [sx, sy] = cells[0];
        let [ex, ey] = *cells.last().unwrap();
        ports
            .entry((sx as i32, sy as i32, seg.dir_in))
            .or_default()
            .has_input = true;
        ports
            .entry((ex as i32, ey as i32, seg.dir_out))
            .or_default()
            .has_output = true;
        expanded_segments.push((cells[0], *cells.last().unwrap()));
    }

    // 2. 逐段检查首尾对接的相邻格是否存在反向匹配端口。
    for (idx, (seg, &([sx, sy], [ex, ey]))) in
        segments.iter().zip(expanded_segments.iter()).enumerate()
    {
        let (dx, dy) = seg.dir_in.delta();
        let up = (sx as i32 + dx, sy as i32 + dy, seg.dir_in.opposite());
        if !ports.get(&up).is_some_and(|p| p.has_output) {
            issues.warning(
                IssueCode::Port,
                &[[sx, sy]],
                format!(
                    "第 {idx} 条{}起点 ({sx},{sy}) 的 {:?} 侧未对接有效输出口",
                    spec.label, seg.dir_in
                ),
            );
        }
        let (dx, dy) = seg.dir_out.delta();
        let dn = (ex as i32 + dx, ey as i32 + dy, seg.dir_out.opposite());
        if !ports.get(&dn).is_some_and(|p| p.has_input) {
            issues.warning(
                IssueCode::Port,
                &[[ex, ey]],
                format!(
                    "第 {idx} 条{}终点 ({ex},{ey}) 的 {:?} 侧未对接有效输入口",
                    spec.label, seg.dir_out
                ),
            );
        }
    }
    Ok(total_cells)
}

/// 校验基地内部暗管配对端点是否为有效的暗管入口/出口。
pub(super) fn validate_conduits(
    conduits: &[[[u16; 2]; 2]],
    conduits_by_pos: &HashMap<[u16; 2], ConduitFlow>,
    issues: &mut IssueSink,
) {
    for &[from_pos, to_pos] in conduits {
        if conduits_by_pos.get(&from_pos) != Some(&ConduitFlow::Inlet) {
            issues.error(
                IssueCode::Port,
                &[from_pos],
                format!(
                    "暗管配对起点 ({},{}) 不是有效的暗管入口",
                    from_pos[0], from_pos[1]
                ),
            );
        }
        if conduits_by_pos.get(&to_pos) != Some(&ConduitFlow::Outlet) {
            issues.error(
                IssueCode::Port,
                &[to_pos],
                format!(
                    "暗管配对终点 ({},{}) 不是有效的暗管出口",
                    to_pos[0], to_pos[1]
                ),
            );
        }
    }
}

/// 校验基地管道物流件上限以及固定外沿 / 自建组件两类仓库存取线硬约束。
pub(super) fn validate_base_specs(
    base: &BaseAreaDef,
    factory: &BaseFactory,
    building_counts: &BTreeMap<BuildingId, u32>,
    issues: &mut IssueSink,
) {
    for &(kind, limit) in base.building_limits {
        let count = *building_counts.get(&kind).unwrap_or(&0);
        if count > limit {
            issues.error(
                IssueCode::Limit,
                &[],
                format!(
                    "{}数量 {count} 超出基地上限 {limit}",
                    CATALOG.building(kind).name
                ),
            );
        }
    }

    match base.warehouse_bus {
        WarehouseBusSpec::FixedPerimeter { edges } => {
            validate_fixed_perimeter_bus(base, factory, edges, issues);
        }
        WarehouseBusSpec::BuildableComponents => {
            validate_buildable_bus(factory, issues);
        }
    }
}

/// 校验固定外沿存取线基地：禁止自建存取线组件，且所有仓库存取口须贴合允许边界并朝内对接。
fn validate_fixed_perimeter_bus(
    base: &BaseAreaDef,
    factory: &BaseFactory,
    edges: &[Direction],
    issues: &mut IssueSink,
) {
    for b in &factory.buildings {
        let def = CATALOG.building(b.kind);
        match def.warehouse_role() {
            Some(WarehouseRole::BusSource | WarehouseRole::BusSegment) => {
                issues.error(
                    IssueCode::Config,
                    &[b.pos],
                    format!(
                        "固定外沿存取线基地禁止摆放 {}({},{})",
                        def.name, b.pos[0], b.pos[1]
                    ),
                );
            }
            Some(WarehouseRole::Unloader | WarehouseRole::Loader) => {
                let (fw, fh) = rotate_footprint(def.width as u16, def.height as u16, b.rot);
                let port_dir = def.ports[0].dir.rotate_cw(b.rot);
                let [x0, y0] = b.pos;
                let aligned = edges.iter().any(|&edge| {
                    let flush = match edge {
                        Direction::North => y0 == 0 && fh == 1,
                        Direction::South => y0.checked_add(fh) == Some(base.height) && fh == 1,
                        Direction::West => x0 == 0 && fw == 1,
                        Direction::East => x0.checked_add(fw) == Some(base.width) && fw == 1,
                    };
                    flush && port_dir == edge.opposite()
                });
                if !aligned {
                    issues.error(
                        IssueCode::Port,
                        &[b.pos],
                        format!(
                            "{}({x0},{y0}, rot={}°) 未贴合并朝内对接基地固定存取线边界",
                            def.name, b.rot
                        ),
                    );
                }
            }
            _ => {}
        }
    }
}

/// 校验自建存取线基地：存取线须逐级连回源桩，存取口须以背部贴合已连通的源桩或存取线。
fn validate_buildable_bus(factory: &BaseFactory, issues: &mut IssueSink) {
    let mut source_cells: HashSet<(u16, u16)> = HashSet::new();
    let mut segment_cells: HashSet<(u16, u16)> = HashSet::new();
    let mut segment_instances: Vec<([u16; 2], u16, u16)> = Vec::new();
    let mut io_instances: Vec<(&'static str, [u16; 2], u16, u16, Direction)> = Vec::new();

    for b in &factory.buildings {
        let def = CATALOG.building(b.kind);
        let (fw, fh) = rotate_footprint(def.width as u16, def.height as u16, b.rot);
        let [x0, y0] = b.pos;
        match def.warehouse_role() {
            Some(WarehouseRole::BusSource) => {
                for dx in 0..fw {
                    for dy in 0..fh {
                        if let (Some(cx), Some(cy)) = (x0.checked_add(dx), y0.checked_add(dy)) {
                            source_cells.insert((cx, cy));
                        }
                    }
                }
            }
            Some(WarehouseRole::BusSegment) => {
                for dx in 0..fw {
                    for dy in 0..fh {
                        if let (Some(cx), Some(cy)) = (x0.checked_add(dx), y0.checked_add(dy)) {
                            segment_cells.insert((cx, cy));
                        }
                    }
                }
                segment_instances.push((b.pos, fw, fh));
            }
            Some(WarehouseRole::Unloader | WarehouseRole::Loader) => {
                let port_dir = def
                    .ports
                    .first()
                    .map(|port| port.dir.rotate_cw(b.rot))
                    .unwrap_or(Direction::North);
                io_instances.push((def.name, b.pos, fw, fh, port_dir.opposite()));
            }
            _ => {}
        }
    }

    // 从全部源桩出发做四邻域 DFS，收集已连通的存取线网格集合。
    let mut connected: HashSet<(u16, u16)> = source_cells.clone();
    let mut stack: Vec<(u16, u16)> = source_cells.into_iter().collect();
    while let Some((cx, cy)) = stack.pop() {
        for (dx, dy) in [(1i32, 0), (-1, 0), (0, 1), (0, -1)] {
            let nx = i32::from(cx) + dx;
            let ny = i32::from(cy) + dy;
            if let (Ok(ux), Ok(uy)) = (u16::try_from(nx), u16::try_from(ny)) {
                let nb = (ux, uy);
                if segment_cells.contains(&nb) && connected.insert(nb) {
                    stack.push(nb);
                }
            }
        }
    }

    for ([x0, y0], fw, fh) in segment_instances {
        let is_connected = (0..fw).any(|dx| {
            let Some(cx) = x0.checked_add(dx) else {
                return false;
            };
            (0..fh).any(|dy| {
                y0.checked_add(dy)
                    .is_some_and(|cy| connected.contains(&(cx, cy)))
            })
        });
        if !is_connected {
            issues.error(
                IssueCode::Path,
                &[[x0, y0]],
                format!("存取线基段 ({x0},{y0}) 未与任何存取线源桩连通"),
            );
        }
    }

    for (name, [x0, y0], fw, fh, back) in io_instances {
        let touches_bus = back_side_touches(x0, y0, fw, fh, back, &connected);
        if !touches_bus {
            issues.error(
                IssueCode::Path,
                &[[x0, y0]],
                format!("{name}({x0},{y0}) 背部未贴合已连通的存取线源桩或基段"),
            );
        }
    }
}

/// 判断建筑背侧外沿的相邻格中是否至少有一格属于已连通到源桩的存取线组件。
fn back_side_touches(
    x0: u16,
    y0: u16,
    fw: u16,
    fh: u16,
    back: Direction,
    connected: &HashSet<(u16, u16)>,
) -> bool {
    match back {
        Direction::North => y0.checked_sub(1).is_some_and(|ny| {
            (0..fw).any(|dx| {
                x0.checked_add(dx)
                    .is_some_and(|cx| connected.contains(&(cx, ny)))
            })
        }),
        Direction::South => y0.checked_add(fh).is_some_and(|ny| {
            (0..fw).any(|dx| {
                x0.checked_add(dx)
                    .is_some_and(|cx| connected.contains(&(cx, ny)))
            })
        }),
        Direction::West => x0.checked_sub(1).is_some_and(|nx| {
            (0..fh).any(|dy| {
                y0.checked_add(dy)
                    .is_some_and(|cy| connected.contains(&(nx, cy)))
            })
        }),
        Direction::East => x0.checked_add(fw).is_some_and(|nx| {
            (0..fh).any(|dy| {
                y0.checked_add(dy)
                    .is_some_and(|cy| connected.contains(&(nx, cy)))
            })
        }),
    }
}
