//! 单座基地实体工厂的静态空间、端口、字段合法性与地区规格校验器。
//!
//! 职责拆分：
//! - `mod`：`validate_factory` 顶层编排、建筑摆放空间占位与阵列区重合校验；
//! - `config`：单个建筑实例的配置字段、运行模式、分口与预装物料合法性校验；
//! - `network`：路径层对接、暗管配对与仓库存取线连通性校验。

mod config;
mod network;

use std::collections::{BTreeMap, HashMap, HashSet};

use aic_data::{
    BaseAreaDef, BuildingId, BuildingRole, CATALOG, ConduitFlow, Direction, HeightRange,
    LogisticsKind, PlacementScope, PortFlow, PortKind, RangeEffect,
};

use crate::error::SimError;
use crate::factory::geometry::{
    WorldRect, collect_power_ranges, is_building_powered, is_building_unpowered, range_world_rect,
    resolve_building_mode, rotate_footprint, rotate_point,
};
use crate::factory::schema::{
    BaseFactory, IssueCode, IssueSeverity, ValidationIssue, ValidationReport,
};
use config::{admission_external_source_faces_inward, validate_building_config};
use network::{PathLayerSpec, validate_base_specs, validate_conduits, validate_path_layer};

/// 按网格坐标索引的统一高度占位表（同格允许高度区间不相交的多个实体共存）。
pub(super) type CellOccupancyGrid = HashMap<(u16, u16), Vec<(BuildingId, [u16; 2])>>;

/// 网格端口表：记录每个 `(x, y, 朝向)` 上存在的输入/输出端口。
pub(super) type PortPresenceMap = HashMap<(i32, i32, Direction), PortPresence>;

/// 单个网格朝向面上的端口存在标记。
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct PortPresence {
    /// 是否存在输入口（含激活输入口）。
    pub(super) has_input: bool,
    /// 是否存在输出口。
    pub(super) has_output: bool,
}

/// 校验过程中收集结构化问题。
#[derive(Default)]
pub(super) struct IssueSink {
    pub(super) items: Vec<ValidationIssue>,
}

impl IssueSink {
    pub(super) fn error(&mut self, code: IssueCode, cells: &[[u16; 2]], message: String) {
        self.push(IssueSeverity::Error, code, cells, message);
    }

    pub(super) fn warning(&mut self, code: IssueCode, cells: &[[u16; 2]], message: String) {
        self.push(IssueSeverity::Warning, code, cells, message);
    }

    fn push(
        &mut self,
        severity: IssueSeverity,
        code: IssueCode,
        cells: &[[u16; 2]],
        message: String,
    ) {
        self.items.push(ValidationIssue {
            severity,
            code,
            cells: cells.to_vec(),
            message,
        });
    }
}

/// 执行单座基地实体工厂的静态空间、端口、字段合法性与地区规格校验。
///
/// 校验步骤：
/// 1. 收集本基地所有有效供电覆盖范围；
/// 2. 逐建筑校验旋转角、运行模式、字段与原型匹配度、供电覆盖、越界、按高度区间统一碰撞与端口登记；
/// 3. 逐条校验地面传送带与高架管道路径的越界、高度区间碰撞及首尾端口对接（支持连续路径段首尾互认）；
/// 4. 校验阵列区之间必须完全重合或完全分离，且阵列区内不得有非传送带地面占用（悬空管道不影响阵列）；
/// 5. 校验暗管配对端点、地区管道许可、管道物流上限及仓库存取线约束。
pub fn validate_factory(
    base: &BaseAreaDef,
    factory: &BaseFactory,
) -> Result<ValidationReport, SimError> {
    let bw = base.width;
    let bh = base.height;
    let region_def = CATALOG.region(base.region);
    let mut issues = IssueSink::default();
    let mut building_counts: BTreeMap<BuildingId, u32> = BTreeMap::new();
    let mut power_demand: u32 = 0;

    let mut cell_grid: CellOccupancyGrid = HashMap::new();
    let mut conduits_by_pos: HashMap<[u16; 2], ConduitFlow> = HashMap::new();
    let mut belt_ports: PortPresenceMap = HashMap::new();
    let mut pipe_ports: PortPresenceMap = HashMap::new();
    let mut formation_zones: Vec<(BuildingId, WorldRect)> = Vec::new();

    // 1. 收集本基地所有已启用供电设施的空间覆盖范围。
    let power_ranges = collect_power_ranges(factory);

    // 2. 逐建筑校验合法性、累加额定耗电、登记双层占位网格与物理端口表。
    for b in &factory.buildings {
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
        if matches!(def.role, BuildingRole::VirtualFormation) {
            issues.error(
                IssueCode::Config,
                &[b.pos],
                format!(
                    "{} 是阵列虚拟设备的配方占位定义，不能作为实体摆放；阵列区由明晦炉配置自动产生",
                    def.name
                ),
            );
            continue;
        }
        if matches!(
            def.role,
            BuildingRole::Logistics {
                kind: LogisticsKind::Path,
                ..
            }
        ) {
            issues.error(
                IssueCode::Config,
                &[b.pos],
                format!(
                    "{} 是连续路径原型，不能作为建筑摆放在 buildings 中，请在 belts / pipes 中声明路径段",
                    def.name
                ),
            );
            continue;
        }
        if def.placement == PlacementScope::Field {
            issues.error(
                IssueCode::Config,
                &[b.pos],
                format!(
                    "{}({},{}) 仅允许摆放在野外资源带，不能摆放在基地内",
                    def.name, b.pos[0], b.pos[1]
                ),
            );
            continue;
        }
        *building_counts.entry(b.kind).or_insert(0) += 1;
        for range in def.ranges {
            if matches!(range.effect, RangeEffect::FormationZone { .. }) {
                formation_zones.push((
                    b.kind,
                    range_world_rect(b.pos, def.width, def.height, b.rot, range.rect),
                ));
            }
        }

        if !region_def.supports_pipes
            && (def.is_pipe_layer() || matches!(def.role, BuildingRole::Conduit { .. }))
        {
            issues.error(
                IssueCode::Config,
                &[b.pos],
                format!(
                    "地区「{}」不支持管道物流，禁止摆放 {}({},{})",
                    region_def.name, def.name, b.pos[0], b.pos[1]
                ),
            );
        }

        validate_building_config(b, def, mode, &mut issues);
        if b.source.is_some()
            && matches!(
                def.role,
                BuildingRole::Logistics {
                    kind: LogisticsKind::Admission,
                    ..
                }
            )
            && !admission_external_source_faces_inward(bw, bh, b, def, mode)
        {
            issues.error(
                IssueCode::Config,
                &[b.pos],
                format!(
                    "{}({},{}) 外部供料仅允许贴边且由外向内接入",
                    def.name, b.pos[0], b.pos[1]
                ),
            );
        }

        let (fw, fh) = rotate_footprint(def.width as u16, def.height as u16, b.rot);
        let powered = is_building_powered(&power_ranges, b.pos, fw, fh);

        if !b.disabled && powered {
            power_demand += def.power_demand();
        }
        if is_building_unpowered(b, def, &power_ranges, powered) {
            issues.warning(
                IssueCode::Power,
                &[b.pos],
                format!(
                    "{}({},{}) 耗电 {}W 但未处于任何供电范围内",
                    def.name,
                    b.pos[0],
                    b.pos[1],
                    def.power_demand()
                ),
            );
        }

        let [x0, y0] = b.pos;
        if x0.checked_add(fw).is_none_or(|x1| x1 > bw)
            || y0.checked_add(fh).is_none_or(|y1| y1 > bh)
        {
            issues.error(
                IssueCode::Boundary,
                &[b.pos],
                format!(
                    "{}（{}×{}，rot={}°）位于 ({},{}) 超出基地边界 {}×{}",
                    def.name, fw, fh, b.rot, x0, y0, bw, bh
                ),
            );
        }

        let subject = format!("{}({x0},{y0})", def.name);
        for dx in 0..fw {
            for dy in 0..fh {
                let (Some(cx), Some(cy)) = (x0.checked_add(dx), y0.checked_add(dy)) else {
                    continue;
                };
                try_place_cell(
                    &mut cell_grid,
                    (cx, cy),
                    b.kind,
                    b.pos,
                    &subject,
                    &mut issues,
                );
            }
        }

        if let BuildingRole::Conduit { flow, .. } = def.role {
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
            let key = (
                i32::from(x0) + i32::from(rx),
                i32::from(y0) + i32::from(ry),
                rd,
            );
            let map = match port.kind {
                PortKind::Belt => &mut belt_ports,
                PortKind::Pipe => &mut pipe_ports,
            };
            let entry = map.entry(key).or_default();
            match port.flow {
                PortFlow::Input | PortFlow::ActivationInput => entry.has_input = true,
                PortFlow::Output => entry.has_output = true,
            }
        }
    }

    // 3. 分别校验地面传送带层与高架管道层的折线路径越界、碰撞与端点对接。
    if !region_def.supports_pipes && !factory.pipes.is_empty() {
        issues.error(
            IssueCode::Config,
            &[],
            format!(
                "地区「{}」不支持管道物流，禁止铺设 {} 条高架管道",
                region_def.name,
                factory.pipes.len()
            ),
        );
    }

    let belt_cells = validate_path_layer(
        PathLayerSpec {
            zone: base.zone,
            label: "传送带",
            tile_kind: BuildingId::Belt,
            base_width: bw,
            base_height: bh,
        },
        &factory.belts,
        &mut cell_grid,
        &mut belt_ports,
        &mut issues,
    )?;

    let pipe_cells = validate_path_layer(
        PathLayerSpec {
            zone: base.zone,
            label: "管道",
            tile_kind: BuildingId::Pipe,
            base_width: bw,
            base_height: bh,
        },
        &factory.pipes,
        &mut cell_grid,
        &mut pipe_ports,
        &mut issues,
    )?;

    // 4. 校验阵列区之间完全重合或分离，且阵列区内不得有传送带以外的地面占用。
    validate_formation_zones(&formation_zones, &cell_grid, bw, bh, &mut issues);

    // 5. 校验暗管配对端点、管道物流件上限及基地仓库存取线规则。
    validate_conduits(&factory.conduits, &conduits_by_pos, &mut issues);
    validate_base_specs(base, factory, &building_counts, &mut issues);

    let ground_occupied_cells = cell_grid
        .values()
        .filter(|occupants| {
            occupants.iter().any(|&(kind, _)| {
                CATALOG
                    .building(kind)
                    .height_range
                    .overlaps(HeightRange::GROUND)
            })
        })
        .count();

    Ok(ValidationReport {
        region: base.region.to_string(),
        zone: base.zone.to_string(),
        zone_name: base.zone_name.to_string(),
        base_name: base.name.to_string(),
        width: bw,
        height: bh,
        ground_occupied_cells,
        total_cells: (bw as usize) * (bh as usize),
        belt_cells,
        pipe_cells,
        building_counts,
        power_demand,
        issues: issues.items,
    })
}

/// 将建筑或路径格写入统一高度占位表；若同格已有高度区间重叠的实体，则记录碰撞错误。
pub(super) fn try_place_cell(
    grid: &mut CellOccupancyGrid,
    cell: (u16, u16),
    kind: BuildingId,
    pos: [u16; 2],
    subject: &str,
    issues: &mut IssueSink,
) {
    let def = CATALOG.building(kind);
    let occupants = grid.entry(cell).or_default();
    if let Some(&(prev_kind, prev_pos)) = occupants
        .iter()
        .find(|&&(prev_kind, _)| def.collides_with(CATALOG.building(prev_kind)))
    {
        let prev_def = CATALOG.building(prev_kind);
        let detail = if prev_def.height_range != def.height_range {
            format!(
                "（高度 {}~{} / {}~{}）",
                prev_def.height_range.min,
                prev_def.height_range.max,
                def.height_range.min,
                def.height_range.max
            )
        } else {
            String::new()
        };
        issues.error(
            IssueCode::Overlap,
            &[[cell.0, cell.1]],
            format!(
                "网格 ({},{}) 存在重叠：{}({},{}) 与 {}{detail}",
                cell.0, cell.1, prev_def.name, prev_pos[0], prev_pos[1], subject
            ),
        );
    } else {
        occupants.push((kind, pos));
    }
}

/// 校验阵列区：任意两个阵列区必须完全重合或完全分离，且阵列区内不得有传送带以外的地面占用。
/// 悬空管道不占据地面高度，可以穿过阵列区且不影响阵列。
fn validate_formation_zones(
    areas: &[(BuildingId, WorldRect)],
    cell_grid: &CellOccupancyGrid,
    bw: u16,
    bh: u16,
    issues: &mut IssueSink,
) {
    for (index, &(kind, rect)) in areas.iter().enumerate() {
        for &(other_kind, other_rect) in &areas[index + 1..] {
            if rects_overlap(rect, other_rect) && rect != other_rect {
                issues.error(
                    IssueCode::Overlap,
                    &[],
                    format!(
                        "{} 与 {} 的阵列区部分重叠：阵列区必须完全重合或完全分离",
                        CATALOG.building(kind).name,
                        CATALOG.building(other_kind).name
                    ),
                );
            }
        }
    }

    let mut reported: HashSet<(u16, u16)> = HashSet::new();
    for &(_, rect) in areas {
        let (rx, ry, rw, rh) = rect;
        for y in ry..ry + rh {
            if y < 0 || y >= i32::from(bh) {
                continue;
            }
            for x in rx..rx + rw {
                if x < 0 || x >= i32::from(bw) {
                    continue;
                }
                let cell = (x as u16, y as u16);
                if !reported.insert(cell) {
                    continue;
                }
                if let Some(occupants) = cell_grid.get(&cell)
                    && let Some(&(kind, _)) = occupants.iter().find(|&&(kind, _)| {
                        kind != BuildingId::Belt
                            && CATALOG
                                .building(kind)
                                .height_range
                                .overlaps(HeightRange::GROUND)
                    })
                {
                    issues.error(
                        IssueCode::Overlap,
                        &[[cell.0, cell.1]],
                        format!(
                            "阵列区格 ({},{}) 被 {} 侵占：阵列区只允许覆盖传送带格",
                            cell.0,
                            cell.1,
                            CATALOG.building(kind).name
                        ),
                    );
                }
            }
        }
    }
}

/// 判断两个轴对齐矩形是否有面积交集。
fn rects_overlap(a: WorldRect, b: WorldRect) -> bool {
    let (ax, ay, aw, ah) = a;
    let (bx, by, bw, bh) = b;
    ax < bx + bw && bx < ax + aw && ay < by + bh && by < ay + ah
}
