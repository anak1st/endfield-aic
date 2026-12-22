//! 传送带与高架管道路径的查找、正交拐点压缩、单格拆分与在线替换纯逻辑。

use aic_data::{BuildingId, BuildingRole, CATALOG, Direction, LogisticsKind, PortKind};
use aic_sim::factory::{BaseFactory, PathSegment, expand_path};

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
