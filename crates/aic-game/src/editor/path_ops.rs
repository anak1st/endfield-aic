//! 传送带与高架管道路径的查找、正交拐点压缩、单格拆分与在线替换纯逻辑。

use std::collections::HashSet;

use aic_data::{BuildingId, BuildingRole, CATALOG, Direction, LogisticsKind, PortFlow, PortKind};
use aic_sim::factory::{BaseFactory, BuildingPlacement, PathSegment, expand_path};

/// 路径段被删除单格或在线替换功能件后产生的运行态迁移描述。
#[derive(Debug, Clone)]
pub(crate) struct SplitPathMigration {
    /// 所属通道类型（传送带或管道）。
    pub channel: PortKind,
    /// 原路径段展开后的全部格坐标。
    pub old_cells: Vec<[u16; 2]>,
    /// 被移除（或被 1×1 功能件替换）的网格坐标。
    pub removed_cell: [u16; 2],
    /// 拆分后存活的 0~2 条新路径段及其展开格坐标。
    pub new_segments: Vec<Vec<[u16; 2]>>,
}

/// 返回指定通道对应的路径段切片只读引用。
pub(crate) fn path_segments(factory: &BaseFactory, channel: PortKind) -> &[PathSegment] {
    match channel {
        PortKind::Belt => &factory.belts,
        PortKind::Pipe => &factory.pipes,
    }
}

/// 返回指定通道对应的路径段列表可变引用。
pub(crate) fn path_segments_mut(
    factory: &mut BaseFactory,
    channel: PortKind,
) -> &mut Vec<PathSegment> {
    match channel {
        PortKind::Belt => &mut factory.belts,
        PortKind::Pipe => &mut factory.pipes,
    }
}

/// 返回指定通道的中文显示名。
pub(crate) const fn channel_label(channel: PortKind) -> &'static str {
    match channel {
        PortKind::Belt => "传送带",
        PortKind::Pipe => "管道",
    }
}

/// 命中路径段查询结果：`(路径段下标, 展开格序列, 命中格下标)`。
pub(crate) struct MatchedPathCell {
    pub segment_index: usize,
    pub cells: Vec<[u16; 2]>,
    pub cell_index: usize,
}

/// 拆分单条路径段的结果：残余路径段与其对应的逐格坐标序列。
pub(crate) struct SplitSegments {
    pub segments: Vec<PathSegment>,
    pub cell_lists: Vec<Vec<[u16; 2]>>,
}

/// 查找包含目标网格坐标的路径段，返回 `(段下标, 展开格序列, 命中格下标)`。
pub(crate) fn find_segment_containing_cell(
    zone: &str,
    channel: PortKind,
    segments: &[PathSegment],
    cell: [u16; 2],
) -> Result<Option<MatchedPathCell>, String> {
    let label = channel_label(channel);
    for (segment_index, seg) in segments.iter().enumerate() {
        let cells =
            expand_path(zone, label, segment_index, &seg.pts).map_err(|err| err.to_string())?;
        if let Some(cell_index) = cells.iter().position(|&pos| pos == cell) {
            return Ok(Some(MatchedPathCell {
                segment_index,
                cells,
                cell_index,
            }));
        }
    }
    Ok(None)
}

/// 将连续正交格坐标序列压缩为最小拐点列表（保留起点、所有转向点与终点）。
pub(crate) fn compress_cells_to_pts(cells: &[[u16; 2]]) -> Vec<[u16; 2]> {
    if cells.len() <= 2 {
        return cells.to_vec();
    }
    let mut pts = Vec::with_capacity(cells.len());
    pts.push(cells[0]);
    for i in 1..cells.len() - 1 {
        let dx1 = i32::from(cells[i][0]) - i32::from(cells[i - 1][0]);
        let dy1 = i32::from(cells[i][1]) - i32::from(cells[i - 1][1]);
        let dx2 = i32::from(cells[i + 1][0]) - i32::from(cells[i][0]);
        let dy2 = i32::from(cells[i + 1][1]) - i32::from(cells[i][1]);
        if dx1 != dx2 || dy1 != dy2 {
            pts.push(cells[i]);
        }
    }
    pts.push(*cells.last().unwrap());
    pts
}

/// 计算相邻两格 `from → to` 的四邻域方向。
pub(crate) fn direction_between(from: [u16; 2], to: [u16; 2]) -> Option<Direction> {
    let dx = i32::from(to[0]) - i32::from(from[0]);
    let dy = i32::from(to[1]) - i32::from(from[1]);
    match (dx, dy) {
        (0, -1) => Some(Direction::North),
        (1, 0) => Some(Direction::East),
        (0, 1) => Some(Direction::South),
        (-1, 0) => Some(Direction::West),
        _ => None,
    }
}

/// 从单条路径段中移除指定下标的网格，并自动拆分为 0~2 条方向合法的残余路径段。
pub(crate) fn split_segment_removing_cell(
    seg: &PathSegment,
    cells: &[[u16; 2]],
    remove_idx: usize,
) -> Result<SplitSegments, String> {
    let mut out_segments = Vec::new();
    let mut out_cells = Vec::new();

    if remove_idx > 0 {
        let left = &cells[..remove_idx];
        let dir_out = direction_between(cells[remove_idx - 1], cells[remove_idx])
            .ok_or_else(|| "路径相邻格不连续，无法拆分".to_string())?;
        out_segments.push(PathSegment {
            dir_in: seg.dir_in,
            dir_out,
            pts: compress_cells_to_pts(left),
        });
        out_cells.push(left.to_vec());
    }

    if remove_idx + 1 < cells.len() {
        let right = &cells[remove_idx + 1..];
        let dir_in = direction_between(cells[remove_idx + 1], cells[remove_idx])
            .ok_or_else(|| "路径相邻格不连续，无法拆分".to_string())?;
        out_segments.push(PathSegment {
            dir_in,
            dir_out: seg.dir_out,
            pts: compress_cells_to_pts(right),
        });
        out_cells.push(right.to_vec());
    }

    Ok(SplitSegments {
        segments: out_segments,
        cell_lists: out_cells,
    })
}

/// 从工厂布局中删除包含指定格的路径单格，返回运行态拆分迁移信息。
pub(crate) fn remove_path_cell(
    zone: &str,
    factory: &mut BaseFactory,
    channel: PortKind,
    cell: [u16; 2],
) -> Result<SplitPathMigration, String> {
    let segments = path_segments_mut(factory, channel);
    let Some(matched) = find_segment_containing_cell(zone, channel, segments, cell)? else {
        return Err(format!(
            "坐标 ({},{}) 处没有{}路径",
            cell[0],
            cell[1],
            channel_label(channel)
        ));
    };
    let old_seg = segments.remove(matched.segment_index);
    let split = split_segment_removing_cell(&old_seg, &matched.cells, matched.cell_index)?;
    for (offset, seg) in split.segments.into_iter().enumerate() {
        segments.insert(matched.segment_index + offset, seg);
    }
    Ok(SplitPathMigration {
        channel,
        old_cells: matched.cells,
        removed_cell: cell,
        new_segments: split.cell_lists,
    })
}

/// 从工厂布局中删除包含指定格的整条连续路径段，返回原路径段展开格坐标列表。
pub(crate) fn remove_path_segment(
    zone: &str,
    factory: &mut BaseFactory,
    channel: PortKind,
    cell: [u16; 2],
) -> Result<Vec<[u16; 2]>, String> {
    let segments = path_segments_mut(factory, channel);
    let Some(matched) = find_segment_containing_cell(zone, channel, segments, cell)? else {
        return Err(format!(
            "坐标 ({},{}) 处没有{}路径",
            cell[0],
            cell[1],
            channel_label(channel)
        ));
    };
    segments.remove(matched.segment_index);
    Ok(matched.cells)
}

/// 若摆放的是 1×1 物流功能件且目标格上恰好存在同通道路径，自动打断该路径并腾出该格。
pub(crate) fn split_path_for_logistics_replacement(
    zone: &str,
    factory: &mut BaseFactory,
    kind: BuildingId,
    pos: [u16; 2],
) -> Result<Option<SplitPathMigration>, String> {
    let def = CATALOG.building(kind);
    let BuildingRole::Logistics {
        channel,
        kind: logistics_kind,
        ..
    } = def.role
    else {
        return Ok(None);
    };
    if logistics_kind == LogisticsKind::Path {
        return Ok(None);
    }
    let segments = path_segments(factory, channel);
    if find_segment_containing_cell(zone, channel, segments, pos)?.is_none() {
        return Ok(None);
    }
    remove_path_cell(zone, factory, channel, pos).map(Some)
}

/// 判断方向是否为水平轴向（东/西）。
const fn is_horizontal(dir: Direction) -> bool {
    matches!(dir, Direction::East | Direction::West)
}

/// 按建筑顺时针旋转角度变换局部端口格坐标。
fn rotate_local_cell(lx: u16, ly: u16, w: u16, h: u16, rot: u16) -> (u16, u16) {
    match rot % 360 {
        90 => (h - 1 - ly, lx),
        180 => (w - 1 - lx, h - 1 - ly),
        270 => (ly, w - 1 - lx),
        _ => (lx, ly),
    }
}

/// 沿方向移动一格，越界（负坐标）返回 `None`。
fn step_cell(pos: [u16; 2], dir: Direction) -> Option<[u16; 2]> {
    let (dx, dy) = dir.delta();
    let nx = i32::from(pos[0]) + dx;
    let ny = i32::from(pos[1]) + dy;
    Some([u16::try_from(nx).ok()?, u16::try_from(ny).ok()?])
}

/// 计算路径段在第 `idx` 格上的 `(进入方向, 离开方向)`。
fn cell_directions(
    seg: &PathSegment,
    cells: &[[u16; 2]],
    idx: usize,
) -> Result<(Direction, Direction), String> {
    let dir_in = if idx == 0 {
        seg.dir_in
    } else {
        direction_between(cells[idx], cells[idx - 1])
            .ok_or_else(|| "路径相邻格不连续".to_string())?
    };
    let dir_out = if idx + 1 == cells.len() {
        seg.dir_out
    } else {
        direction_between(cells[idx], cells[idx + 1])
            .ok_or_else(|| "路径相邻格不连续".to_string())?
    };
    Ok((dir_in, dir_out))
}

/// 基地指定通道上已存在的全部输出口与输入口集合。
struct ChannelPortSets {
    outputs: HashSet<([u16; 2], Direction)>,
    inputs: HashSet<([u16; 2], Direction)>,
}

/// 收集当前基地内全部建筑与已有路径段在指定通道上的输入口与输出口集合。
fn collect_existing_channel_ports(
    zone: &str,
    factory: &BaseFactory,
    channel: PortKind,
) -> Result<ChannelPortSets, String> {
    let mut outputs = HashSet::new();
    let mut inputs = HashSet::new();

    for b in &factory.buildings {
        let def = CATALOG.building(b.kind);
        let mode = b.mode.unwrap_or_else(|| def.default_mode());
        let w = u16::from(def.width);
        let h = u16::from(def.height);
        for p in def.ports {
            if p.kind != channel || !p.mode.is_none_or(|m| m == mode) {
                continue;
            }
            let (rx, ry) = rotate_local_cell(u16::from(p.x), u16::from(p.y), w, h, b.rot);
            let cell = [b.pos[0].saturating_add(rx), b.pos[1].saturating_add(ry)];
            let dir = p.dir.rotate_cw(b.rot);
            match p.flow {
                PortFlow::Output => {
                    outputs.insert((cell, dir));
                }
                PortFlow::Input | PortFlow::ActivationInput => {
                    inputs.insert((cell, dir));
                }
            }
        }
    }

    let label = channel_label(channel);
    for (idx, seg) in path_segments(factory, channel).iter().enumerate() {
        let cells = expand_path(zone, label, idx, &seg.pts).map_err(|err| err.to_string())?;
        if let Some(&first) = cells.first() {
            inputs.insert((first, seg.dir_in));
        }
        if let Some(&last) = cells.last() {
            outputs.insert((last, seg.dir_out));
        }
    }

    Ok(ChannelPortSets { outputs, inputs })
}

/// 铺设一段正交路径，并自动处理：
/// 1. 与已有同通道直行路径发生十字交叉时，自动打断原路径、在交叉格生成桥接器并将新路径分段；
/// 2. 首尾紧邻已有同通道路径的开放端点时，自动调整原端点朝向以无缝接通。
pub(crate) fn insert_path_with_bridges(
    zone: &str,
    factory: &mut BaseFactory,
    channel: PortKind,
    dir_in: Direction,
    dir_out: Direction,
    pts: Vec<[u16; 2]>,
) -> Result<Vec<SplitPathMigration>, String> {
    let label = channel_label(channel);
    let candidate = PathSegment {
        dir_in,
        dir_out,
        pts,
    };
    let new_cells = expand_path(
        zone,
        label,
        path_segments(factory, channel).len(),
        &candidate.pts,
    )
    .map_err(|err| err.to_string())?;

    let mut new_dirs = Vec::with_capacity(new_cells.len());
    for idx in 0..new_cells.len() {
        new_dirs.push(cell_directions(&candidate, &new_cells, idx)?);
    }

    // 1. 探测已有路径的开放端点（仅基于本次新增前的静态布局）
    let existing_ports = collect_existing_channel_ports(zone, factory, channel)?;
    let existing_outputs = existing_ports.outputs;
    let existing_inputs = existing_ports.inputs;

    // 1b. 单格提交恰好落在已有同通道路径的开放首/尾格时，原地弯折该端点方向（用于紧贴端口收口）
    if new_cells.len() == 1 {
        let cell = new_cells[0];
        let segments = path_segments_mut(factory, channel);
        if let Some(matched) = find_segment_containing_cell(zone, channel, segments, cell)? {
            let seg = &mut segments[matched.segment_index];
            let last_idx = matched.cells.len() - 1;
            if matched.cell_index == last_idx {
                let (tail_in, tail_out) = cell_directions(seg, &matched.cells, last_idx)?;
                let tail_connected = step_cell(cell, tail_out)
                    .is_some_and(|dn| existing_inputs.contains(&(dn, tail_out.opposite())));
                if !tail_connected && tail_in == dir_in && dir_out != tail_in {
                    seg.dir_out = dir_out;
                    return Ok(Vec::new());
                }
            }
            if matched.cell_index == 0 {
                let (head_in, head_out) = cell_directions(seg, &matched.cells, 0)?;
                let head_connected = step_cell(cell, head_in)
                    .is_some_and(|up| existing_outputs.contains(&(up, head_in.opposite())));
                if !head_connected && head_out == dir_out && dir_in != head_out {
                    seg.dir_in = dir_in;
                    return Ok(Vec::new());
                }
            }
        }
    }

    // 2. 识别与已有同通道直行路径正交直行交叉的格子
    let mut bridge_indices = Vec::new();
    for (idx, &cell) in new_cells.iter().enumerate() {
        let (n_in, n_out) = new_dirs[idx];
        if n_in != n_out.opposite() {
            continue;
        }
        let segments = path_segments(factory, channel);
        let Some(matched) = find_segment_containing_cell(zone, channel, segments, cell)? else {
            continue;
        };
        let old_seg = &segments[matched.segment_index];
        let (o_in, o_out) = cell_directions(old_seg, &matched.cells, matched.cell_index)?;
        if o_in != o_out.opposite() {
            continue;
        }
        if is_horizontal(n_in) != is_horizontal(o_in) {
            bridge_indices.push(idx);
        }
    }

    // 3. 逐格打断原路径并放置桥接器
    let connector_kind = match channel {
        PortKind::Belt => BuildingId::BeltConnector,
        PortKind::Pipe => BuildingId::PipeConnector,
    };
    let mut migrations = Vec::with_capacity(bridge_indices.len());
    for &idx in &bridge_indices {
        let cell = new_cells[idx];
        let split = remove_path_cell(zone, factory, channel, cell)?;
        migrations.push(split);
        factory
            .buildings
            .push(BuildingPlacement::new(connector_kind, cell));
    }

    // 4. 若新路径首尾紧邻已有同通道路径的开放端点，顺势旋转原端点朝向以无缝对接
    let first_is_bridge = bridge_indices.first().copied() == Some(0);
    if !first_is_bridge && let Some(up_cell) = step_cell(new_cells[0], dir_in) {
        let desired_tail_out = dir_in.opposite();
        let segments = path_segments_mut(factory, channel);
        for (idx, seg) in segments.iter_mut().enumerate() {
            let cells = expand_path(zone, label, idx, &seg.pts).map_err(|err| err.to_string())?;
            if cells.last().copied() != Some(up_cell) {
                continue;
            }
            let (tail_in, tail_out) = cell_directions(seg, &cells, cells.len() - 1)?;
            let tail_connected = step_cell(up_cell, tail_out)
                .is_some_and(|dn| existing_inputs.contains(&(dn, tail_out.opposite())));
            if !tail_connected && tail_in != desired_tail_out {
                seg.dir_out = desired_tail_out;
                break;
            }
        }
    }

    let last_idx = new_cells.len() - 1;
    let last_is_bridge = bridge_indices.last().copied() == Some(last_idx);
    if !last_is_bridge && let Some(dn_cell) = step_cell(new_cells[last_idx], dir_out) {
        let desired_head_in = dir_out.opposite();
        let segments = path_segments_mut(factory, channel);
        for (idx, seg) in segments.iter_mut().enumerate() {
            let cells = expand_path(zone, label, idx, &seg.pts).map_err(|err| err.to_string())?;
            if cells.first().copied() != Some(dn_cell) {
                continue;
            }
            let (head_in, head_out) = cell_directions(seg, &cells, 0)?;
            let head_connected = step_cell(dn_cell, head_in)
                .is_some_and(|up| existing_outputs.contains(&(up, head_in.opposite())));
            if !head_connected && head_out != desired_head_in {
                seg.dir_in = desired_head_in;
                break;
            }
        }
    }

    // 5. 将新路径按桥接格切分为若干连续子段写入工厂
    let mut seg_start = 0usize;
    let push_slice = |from: usize, to: usize, factory: &mut BaseFactory| {
        if from >= to {
            return;
        }
        let slice = &new_cells[from..to];
        let seg_dir_in = new_dirs[from].0;
        let seg_dir_out = new_dirs[to - 1].1;
        path_segments_mut(factory, channel).push(PathSegment {
            dir_in: seg_dir_in,
            dir_out: seg_dir_out,
            pts: compress_cells_to_pts(slice),
        });
    };

    for &b_idx in &bridge_indices {
        push_slice(seg_start, b_idx, factory);
        seg_start = b_idx + 1;
    }
    push_slice(seg_start, new_cells.len(), factory);

    Ok(migrations)
}
