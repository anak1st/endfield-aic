//! 2D 基地网格几何变换、正交路径展开与声明式覆盖范围匹配工具。

use aic_data::{
    BuildingDef, BuildingMode, BuildingRole, CATALOG, LocalRect, PortKind, RangeEffect, RangeMatch,
    WarehouseRole,
};

use crate::error::SimError;
use crate::factory::schema::{BaseFactory, BuildingPlacement};

/// 世界坐标系下的矩形区域 `(x, y, width, height)`。
pub type WorldRect = (i32, i32, i32, i32);

/// 将建筑本地坐标 `(lx, ly)` 按顺时针角度 `rot` 变换到旋转后局部坐标。
pub const fn rotate_point(lx: u16, ly: u16, w: u16, h: u16, rot: u16) -> (u16, u16) {
    match rot % 360 {
        0 => (lx, ly),
        90 => (h - 1 - ly, lx),
        180 => (w - 1 - lx, h - 1 - ly),
        270 => (ly, w - 1 - lx),
        _ => (lx, ly),
    }
}

/// 将带符号的本地矩形按顺时针角度 `rot` 变换为轴对齐包围盒 `(min_x, min_y, width, height)`。
///
/// 通过分别旋转原矩形的四个闭合顶点格坐标，再取旋转后的轴对齐外接包围盒完成无畸变整数变换。
pub fn rotate_rect(lx: i32, ly: i32, rw: i32, rh: i32, bw: i32, bh: i32, rot: u16) -> WorldRect {
    // 1. 列出旋转前本地矩形的四个闭合角格坐标。
    let corners = [
        (lx, ly),
        (lx + rw - 1, ly),
        (lx, ly + rh - 1),
        (lx + rw - 1, ly + rh - 1),
    ];
    let mut min_x = i32::MAX;
    let mut max_x = i32::MIN;
    let mut min_y = i32::MAX;
    let mut max_y = i32::MIN;

    // 2. 围绕建筑占地 `(bw, bh)` 旋转每个角点并更新包围盒极值。
    for (x, y) in corners {
        let (rx, ry) = match rot % 360 {
            0 => (x, y),
            90 => (bh - 1 - y, x),
            180 => (bw - 1 - x, bh - 1 - y),
            270 => (y, bw - 1 - x),
            _ => (x, y),
        };
        min_x = min_x.min(rx);
        max_x = max_x.max(rx);
        min_y = min_y.min(ry);
        max_y = max_y.max(ry);
    }

    // 3. 将闭区间 `[min, max]` 还原为 `(x, y, width, height)`。
    (min_x, min_y, max_x - min_x + 1, max_y - min_y + 1)
}

/// 计算顺时针旋转后的占地宽高 `(w, h)`。
pub const fn rotate_footprint(w: u16, h: u16, rot: u16) -> (u16, u16) {
    match rot % 360 {
        90 | 270 => (h, w),
        _ => (w, h),
    }
}

/// 将建筑声明的本地覆盖矩形变换到基地世界坐标系 `(x, y, width, height)`。
pub fn range_world_rect(pos: [u16; 2], bw: u8, bh: u8, rot: u16, rect: LocalRect) -> WorldRect {
    let (rx, ry, rw, rh) = rotate_rect(
        rect.x as i32,
        rect.y as i32,
        rect.width as i32,
        rect.height as i32,
        bw as i32,
        bh as i32,
        rot,
    );
    (pos[0] as i32 + rx, pos[1] as i32 + ry, rw, rh)
}

/// 按指定的几何判定方式检查覆盖矩形是否命中目标建筑占地矩形。
pub fn range_matches_footprint(
    world_rect: WorldRect,
    match_rule: RangeMatch,
    pos: [u16; 2],
    fw: u16,
    fh: u16,
) -> bool {
    let (rx0, ry0, rw, rh) = world_rect;
    let rx1 = rx0 + rw - 1;
    let ry1 = ry0 + rh - 1;
    let bx0 = pos[0] as i32;
    let by0 = pos[1] as i32;
    let bx1 = bx0 + fw as i32 - 1;
    let by1 = by0 + fh as i32 - 1;
    match match_rule {
        RangeMatch::Intersects | RangeMatch::BeltCells => {
            bx0 <= rx1 && bx1 >= rx0 && by0 <= ry1 && by1 >= ry0
        }
        RangeMatch::Contains => bx0 >= rx0 && by0 >= ry0 && bx1 <= rx1 && by1 <= ry1,
    }
}

/// 解析建筑实际生效的运行模式，并校验其合法性。
pub fn resolve_building_mode(zone: &str, b: &BuildingPlacement) -> Result<BuildingMode, SimError> {
    let def = CATALOG.building(b.kind);
    let mode = b.mode.unwrap_or_else(|| def.default_mode());
    if !def.modes.contains(&mode) {
        return Err(SimError::UnsupportedMode {
            zone: zone.to_string(),
            building: b.kind,
            x: b.pos[0],
            y: b.pos[1],
            mode,
        });
    }
    Ok(mode)
}

/// 将正交折线拐点展开为逐格坐标序列（含首尾格）。
///
/// 校验拐点列表非空且相邻拐点必处于同一行或同一列，连续重复拐点自动去重。
pub fn expand_path(
    zone: &str,
    kind: &'static str,
    index: usize,
    pts: &[[u16; 2]],
) -> Result<Vec<[u16; 2]>, SimError> {
    if pts.is_empty() {
        return Err(SimError::InvalidPath {
            zone: zone.to_string(),
            kind,
            index,
            reason: "拐点列表不能为空".to_string(),
        });
    }
    let mut cells = vec![pts[0]];
    for pair in pts.windows(2) {
        let [x0, y0] = pair[0];
        let [x1, y1] = pair[1];
        if x0 == x1 && y0 == y1 {
            continue;
        }
        // 拒绝斜向线段：物流路径仅允许水平或垂直正交延伸。
        if x0 != x1 && y0 != y1 {
            return Err(SimError::InvalidPath {
                zone: zone.to_string(),
                kind,
                index,
                reason: format!("线段 ({x0},{y0})→({x1},{y1}) 不是水平或垂直正交段"),
            });
        }
        let dx = (x1 as i32 - x0 as i32).signum();
        let dy = (y1 as i32 - y0 as i32).signum();
        let mut x = x0 as i32;
        let mut y = y0 as i32;
        while x != x1 as i32 || y != y1 as i32 {
            x += dx;
            y += dy;
            cells.push([x as u16, y as u16]);
        }
    }
    Ok(cells)
}

/// 收集基地内所有供电覆盖范围（由建筑声明的 `RangeEffect::PowerGrid` 驱动）。
pub fn collect_power_ranges(factory: &BaseFactory) -> Vec<(WorldRect, RangeMatch)> {
    let mut power_ranges = Vec::new();
    for b in &factory.buildings {
        if b.disabled {
            continue;
        }
        let def = CATALOG.building(b.kind);
        for range in def.ranges {
            if range.effect == RangeEffect::PowerGrid {
                power_ranges.push((
                    range_world_rect(b.pos, def.width, def.height, b.rot, range.rect),
                    range.match_rule,
                ));
            }
        }
    }
    power_ranges
}

/// 判定单个建筑实例是否处于本基地有效供电覆盖范围内（若基地无任何供电设施则视为不受供电区限制）。
pub fn is_building_powered(
    power_ranges: &[(WorldRect, RangeMatch)],
    pos: [u16; 2],
    fw: u16,
    fh: u16,
) -> bool {
    power_ranges.is_empty()
        || power_ranges
            .iter()
            .any(|&(rect, rule)| range_matches_footprint(rect, rule, pos, fw, fh))
}

/// 判定建筑实例是否因未落入供电覆盖区而处于异常断电状态（协议储存箱支持无电直通，不判为断电错误）。
pub fn is_building_unpowered(
    b: &BuildingPlacement,
    def: &BuildingDef,
    power_ranges: &[(WorldRect, RangeMatch)],
    powered: bool,
) -> bool {
    !b.disabled
        && !power_ranges.is_empty()
        && def.power.requires_grid()
        && !matches!(
            def.role,
            BuildingRole::Warehouse(WarehouseRole::Stash { .. })
        )
        && !powered
}

/// 判定建筑在指定运行模式下是否带有管道端口或属于暗管端点。
pub fn building_has_pipe_port(def: &BuildingDef, mode: BuildingMode) -> bool {
    matches!(def.role, BuildingRole::Conduit { .. })
        || def
            .ports
            .iter()
            .any(|p| p.kind == PortKind::Pipe && (p.mode.is_none() || p.mode == Some(mode)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 校验非正方形建筑的本地坐标与占地在 0°/90°/180°/270° 旋转下保持严格一致。
    #[test]
    fn rotate_point_and_footprint_cover_all_quadrants() {
        assert_eq!(rotate_footprint(3, 6, 0), (3, 6));
        assert_eq!(rotate_footprint(3, 6, 90), (6, 3));
        assert_eq!(rotate_footprint(3, 6, 180), (3, 6));
        assert_eq!(rotate_footprint(3, 6, 270), (6, 3));

        // 对 (0, 0) 连续顺时针旋转四次应回到原点
        let p90 = rotate_point(0, 0, 3, 6, 90);
        assert_eq!(p90, (5, 0));
        let p180 = rotate_point(0, 0, 3, 6, 180);
        assert_eq!(p180, (2, 5));
        let p270 = rotate_point(0, 0, 3, 6, 270);
        assert_eq!(p270, (0, 2));
        assert_eq!(rotate_point(0, 0, 3, 6, 360), (0, 0));
    }

    /// 校验带负偏移的非对称矩形旋转到四个方向后的包围盒准确无畸变。
    #[test]
    fn rotate_rect_transforms_asymmetric_local_box() {
        // 3×3 建筑东侧紧邻的 5×5 投影区：0° 时位于 (3, -1, 5, 5)
        assert_eq!(rotate_rect(3, -1, 5, 5, 3, 3, 0), (3, -1, 5, 5));
        // 顺时针 90° 后应旋转到南侧：(-1, 3, 5, 5)
        assert_eq!(rotate_rect(3, -1, 5, 5, 3, 3, 90), (-1, 3, 5, 5));
        // 顺时针 180° 后应旋转到西侧：(-5, -1, 5, 5)
        assert_eq!(rotate_rect(3, -1, 5, 5, 3, 3, 180), (-5, -1, 5, 5));
        // 顺时针 270° 后应旋转到北侧：(-1, -5, 5, 5)
        assert_eq!(rotate_rect(3, -1, 5, 5, 3, 3, 270), (-1, -5, 5, 5));
    }

    /// 校验相交匹配与完整包含匹配在边缘部分重叠时的区分语义。
    #[test]
    fn range_matches_footprint_distinguishes_intersects_and_contains() {
        let rect = (10, 10, 5, 5); // 覆盖 x ∈ [10,14], y ∈ [10,14]
        // 完全在内部：两者均命中
        assert!(range_matches_footprint(
            rect,
            RangeMatch::Intersects,
            [11, 11],
            3,
            3
        ));
        assert!(range_matches_footprint(
            rect,
            RangeMatch::Contains,
            [11, 11],
            3,
            3
        ));
        // 仅一格相交（[14,14]）：Intersects 命中，Contains 不命中
        assert!(range_matches_footprint(
            rect,
            RangeMatch::Intersects,
            [14, 14],
            3,
            3
        ));
        assert!(!range_matches_footprint(
            rect,
            RangeMatch::Contains,
            [14, 14],
            3,
            3
        ));
        // 完全相离：两者均不命中
        assert!(!range_matches_footprint(
            rect,
            RangeMatch::Intersects,
            [15, 10],
            2,
            2
        ));
        assert!(!range_matches_footprint(
            rect,
            RangeMatch::Contains,
            [15, 10],
            2,
            2
        ));
    }

    /// 校验正交折线展开的逐格顺序、连续重复拐点去重及非法路径拦截。
    #[test]
    fn expand_path_handles_orthogonal_dedup_and_errors() {
        let cells = expand_path("test", "传送带", 0, &[[2, 2], [2, 2], [4, 2], [4, 0]])
            .expect("合法正交折线应展开成功");
        assert_eq!(cells, vec![[2, 2], [3, 2], [4, 2], [4, 1], [4, 0]]);

        assert!(
            expand_path("test", "传送带", 0, &[]).is_err(),
            "空拐点列表应返回错误"
        );
        assert!(
            expand_path("test", "传送带", 0, &[[0, 0], [2, 3]]).is_err(),
            "斜向线段应被拦截"
        );
    }
}
