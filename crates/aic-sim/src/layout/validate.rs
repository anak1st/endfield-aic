//! 单座基地布局的静态空间、端口、开关合法性与地区规格校验器。

use std::collections::{BTreeMap, HashMap};

use aic_data::{
    BaseAreaDef, BuildingId, BuildingRole, CATALOG, ConduitFlow, Direction, PortFlow, PortKind,
    WarehouseBusSpec, WarehouseRole,
};

use crate::error::SimError;
use crate::layout::geometry::{
    collect_power_ranges, expand_path, range_matches_footprint, resolve_building_mode,
    rotate_footprint, rotate_point,
};
use crate::layout::schema::{BaseLayout, ValidationReport};

/// 执行单座基地布局的静态空间、端口、开关合法性与地区规格校验。
///
/// 校验步骤：
/// 1. 收集本基地所有有效供电覆盖范围；
/// 2. 逐建筑校验旋转角、运行模式、开关/仓储模式合法性、供电覆盖、越界、同层占地碰撞与端口登记；
/// 3. 逐条校验地面传送带与高架管道路径的越界、碰撞及首尾端口对接；
/// 4. 校验高架管道层与地面建筑之间的跨越许可冲突；
/// 5. 校验基地内部暗管配对端点角色及地区存取线部件数量上限。
pub fn layout_validate(
    base: &BaseAreaDef,
    layout: &BaseLayout,
) -> Result<ValidationReport, SimError> {
    let bw = base.width;
    let bh = base.height;
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut building_counts: BTreeMap<BuildingId, u32> = BTreeMap::new();
    let mut power_demand: u32 = 0;

    let mut ground_grid: HashMap<(u16, u16), (BuildingId, [u16; 2])> = HashMap::new();
    let mut pipe_grid: HashMap<(u16, u16), (BuildingId, [u16; 2])> = HashMap::new();
    let mut conduits_by_pos: HashMap<[u16; 2], ConduitFlow> = HashMap::new();
    let mut belt_ports: HashMap<(i32, i32, Direction), (bool, bool)> = HashMap::new();
    let mut pipe_ports: HashMap<(i32, i32, Direction), (bool, bool)> = HashMap::new();

    // 1. 收集本基地所有已启用供电设施的空间覆盖范围。
    let power_ranges = collect_power_ranges(layout);

    // 2. 逐建筑校验合法性、累加额定耗电、登记双层占位网格与物理端口表。
    for b in &layout.buildings {
        if !matches!(b.rot, 0 | 90 | 180 | 270) {
            return Err(SimError::InvalidRotation {
                zone: base.zone.to_string(),
                building: b.kind,
                x: b.pos[0],
                y: b.pos[1],
                rot: b.rot,
            });
        }
        let mode = resolve_building_mode(base.zone, b)?;
        let def = CATALOG.building(b.kind);
        *building_counts.entry(b.kind).or_insert(0) += 1;

        if b.disabled && !def.can_disable() {
            errors.push(format!(
                "{}({},{}) 不支持手动关闭开关（disabled）",
                def.name, b.pos[0], b.pos[1]
            ));
        }
        if b.storage_mode
            && !matches!(def.role, BuildingRole::Warehouse(WarehouseRole::Stash { .. }))
        {
            errors.push(format!(
                "{}({},{}) 不支持仓储模式开关（storage_mode）",
                def.name, b.pos[0], b.pos[1]
            ));
        }

        let (fw, fh) = rotate_footprint(def.width as u16, def.height as u16, b.rot);
        let powered = power_ranges.is_empty()
            || power_ranges
                .iter()
                .any(|&(rect, rule)| range_matches_footprint(rect, rule, b.pos, fw, fh));

        if !b.disabled && powered {
            power_demand += def.power_demand();
        }
        if !b.disabled
            && !power_ranges.is_empty()
            && def.power.requires_grid()
            && !matches!(def.role, BuildingRole::Warehouse(WarehouseRole::Stash { .. }))
            && !powered
        {
            errors.push(format!(
                "{}({},{}) 耗电 {}W 但未处于任何供电范围内",
                def.name,
                b.pos[0],
                b.pos[1],
                def.power_demand()
            ));
        }

        let [x0, y0] = b.pos;
        if x0 + fw > bw || y0 + fh > bh {
            errors.push(format!(
                "{}（{}×{}，rot={}°）位于 ({},{}) 超出基地边界 {}×{}",
                def.name, fw, fh, b.rot, x0, y0, bw, bh
            ));
        }

        let target_grid = if def.is_pipe_layer() {
            &mut pipe_grid
        } else {
            &mut ground_grid
        };
        for dx in 0..fw {
            for dy in 0..fh {
                let cell = (x0 + dx, y0 + dy);
                if let Some((prev_kind, prev_pos)) = target_grid.get(&cell) {
                    errors.push(format!(
                        "网格 ({},{}) 存在重叠：{}({},{}) 与 {}({},{})",
                        cell.0,
                        cell.1,
                        CATALOG.building(*prev_kind).name,
                        prev_pos[0],
                        prev_pos[1],
                        def.name,
                        x0,
                        y0
                    ));
                } else {
                    target_grid.insert(cell, (b.kind, b.pos));
                }
            }
        }

        if let BuildingRole::Conduit { flow } = def.role {
            conduits_by_pos.insert(b.pos, flow);
        }

        for port in def.ports {
            if let Some(req_mode) = port.mode
                && req_mode != mode
            {
                continue;
            }
            let (rx, ry) = rotate_point(
                port.x as u16,
                port.y as u16,
                def.width as u16,
                def.height as u16,
                b.rot,
            );
            let rd = port.dir.rotate_cw(b.rot);
            let key = ((x0 + rx) as i32, (y0 + ry) as i32, rd);
            let map = match port.kind {
                PortKind::Belt => &mut belt_ports,
                PortKind::Pipe => &mut pipe_ports,
            };
            let entry = map.entry(key).or_insert((false, false));
            match port.flow {
                PortFlow::Input | PortFlow::ActivationInput => entry.0 = true,
                PortFlow::Output => entry.1 = true,
            }
        }
    }

    // 3. 分别校验地面传送带层与高架管道层的折线路径越界、碰撞与首尾端口对接。
    let belt_cells = validate_path_layer(
        base.zone,
        "传送带",
        BuildingId::Belt,
        bw,
        bh,
        &layout.belts,
        &mut ground_grid,
        &belt_ports,
        &mut errors,
        &mut warnings,
    )?;

    let pipe_cells = validate_path_layer(
        base.zone,
        "管道",
        BuildingId::Pipe,
        bw,
        bh,
        &layout.pipes,
        &mut pipe_grid,
        &pipe_ports,
        &mut errors,
        &mut warnings,
    )?;

    // 4. 校验高架管道层组件是否非法跨越了不允许高架通过的地面建筑。
    for (&cell, &(pkind, _)) in &pipe_grid {
        if let Some(&(gkind, gpos)) = ground_grid.get(&cell)
            && !CATALOG.building(gkind).allows_pipe_overhead()
        {
            errors.push(format!(
                "高架管道层 ({},{}) 的 {} 与地面建筑 {}({},{}) 冲突",
                cell.0,
                cell.1,
                CATALOG.building(pkind).name,
                CATALOG.building(gkind).name,
                gpos[0],
                gpos[1]
            ));
        }
    }

    // 5. 校验暗管配对端点合法性与地区存取线部件数量上限。
    for &[from_pos, to_pos] in &layout.conduits {
        if conduits_by_pos.get(&from_pos) != Some(&ConduitFlow::Inlet) {
            errors.push(format!(
                "暗管配对起点 ({},{}) 不是有效的暗管入口",
                from_pos[0], from_pos[1]
            ));
        }
        if conduits_by_pos.get(&to_pos) != Some(&ConduitFlow::Outlet) {
            errors.push(format!(
                "暗管配对终点 ({},{}) 不是有效的暗管出口",
                to_pos[0], to_pos[1]
            ));
        }
    }

    if let WarehouseBusSpec::BuildableComponents {
        max_sources,
        max_segments,
    } = base.warehouse_bus
    {
        let sources = *building_counts
            .get(&BuildingId::WarehouseBusSource)
            .unwrap_or(&0);
        let segments = *building_counts
            .get(&BuildingId::WarehouseBusSegment)
            .unwrap_or(&0);
        if let Some(limit) = max_sources
            && sources > u32::from(limit)
        {
            errors.push(format!("存取线源桩数量 {sources} 超出基地上限 {limit}"));
        }
        if let Some(limit) = max_segments
            && segments > u32::from(limit)
        {
            errors.push(format!("存取线基段数量 {segments} 超出基地上限 {limit}"));
        }
    }

    Ok(ValidationReport {
        region: base.region.to_string(),
        zone: base.zone.to_string(),
        zone_name: base.zone_name.to_string(),
        base_name: base.name.to_string(),
        width: bw,
        height: bh,
        ground_occupied_cells: ground_grid.len(),
        total_cells: (bw as usize) * (bh as usize),
        belt_cells,
        pipe_cells,
        building_counts,
        power_demand,
        errors,
        warnings,
    })
}

/// 统一校验传送带或高架管道路径段的越界、碰撞与端点对接情况。
#[allow(clippy::too_many_arguments)]
fn validate_path_layer(
    zone: &str,
    label: &'static str,
    tile_kind: BuildingId,
    bw: u16,
    bh: u16,
    segments: &[crate::layout::schema::PathSegment],
    grid: &mut HashMap<(u16, u16), (BuildingId, [u16; 2])>,
    ports: &HashMap<(i32, i32, Direction), (bool, bool)>,
    errors: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> Result<usize, SimError> {
    let mut total_cells = 0usize;
    for (idx, seg) in segments.iter().enumerate() {
        let cells = expand_path(zone, label, idx, &seg.pts)?;
        total_cells += cells.len();
        for &[cx, cy] in &cells {
            if cx >= bw || cy >= bh {
                errors.push(format!("第 {idx} 条{label}格 ({cx},{cy}) 超出基地边界"));
                continue;
            }
            if let Some((prev_kind, prev_pos)) = grid.get(&(cx, cy)) {
                errors.push(format!(
                    "第 {idx} 条{label}格 ({cx},{cy}) 与 {}({},{}) 冲突",
                    CATALOG.building(*prev_kind).name,
                    prev_pos[0],
                    prev_pos[1]
                ));
            } else {
                grid.insert((cx, cy), (tile_kind, [cx, cy]));
            }
        }
        let [sx, sy] = cells[0];
        let (dx, dy) = seg.dir_in.delta();
        let up = (sx as i32 + dx, sy as i32 + dy, seg.dir_in.opposite());
        if !ports.get(&up).is_some_and(|p| p.1) {
            warnings.push(format!(
                "第 {idx} 条{label}起点 ({sx},{sy}) 的 {:?} 侧未对接有效输出口",
                seg.dir_in
            ));
        }
        let [ex, ey] = *cells.last().unwrap();
        let (dx, dy) = seg.dir_out.delta();
        let dn = (ex as i32 + dx, ey as i32 + dy, seg.dir_out.opposite());
        if !ports.get(&dn).is_some_and(|p| p.0) {
            warnings.push(format!(
                "第 {idx} 条{label}终点 ({ex},{ey}) 的 {:?} 侧未对接有效输入口",
                seg.dir_out
            ));
        }
    }
    Ok(total_cells)
}
