//! 单座基地实体工厂的静态空间、端口、字段合法性与地区规格校验器。

use std::collections::{BTreeMap, HashMap, HashSet};

use aic_data::{
    BaseAreaDef, BuildingDef, BuildingId, BuildingMode, BuildingRole, CATALOG, ConduitFlow,
    Direction, HeightRange, LogisticsKind, PlacementScope, PortFlow, PortKind, RangeEffect,
    WarehouseBusSpec, WarehouseRole,
};

use crate::error::SimError;
use crate::factory::geometry::{
    WorldRect, collect_power_ranges, expand_path, is_building_powered, is_building_unpowered,
    range_world_rect, resolve_building_mode, rotate_footprint, rotate_point,
};
use crate::factory::schema::{
    BaseFactory, BuildingPlacement, IssueCode, IssueSeverity, ValidationIssue, ValidationReport,
};

/// 按网格坐标索引的统一高度占位表（同格允许高度区间不相交的多个实体共存）。
type CellOccupancyGrid = HashMap<(u16, u16), Vec<(BuildingId, [u16; 2])>>;

/// 校验过程中收集结构化问题。
#[derive(Default)]
struct IssueSink {
    items: Vec<ValidationIssue>,
}

impl IssueSink {
    fn error(&mut self, code: IssueCode, cells: &[[u16; 2]], message: String) {
        self.push(IssueSeverity::Error, code, cells, message);
    }

    fn warning(&mut self, code: IssueCode, cells: &[[u16; 2]], message: String) {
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
pub fn factory_validate(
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
    let mut belt_ports: HashMap<(i32, i32, Direction), (bool, bool)> = HashMap::new();
    let mut pipe_ports: HashMap<(i32, i32, Direction), (bool, bool)> = HashMap::new();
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
            issues.error(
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
            let entry = map.entry(key).or_insert((false, false));
            match port.flow {
                PortFlow::Input | PortFlow::ActivationInput => entry.0 = true,
                PortFlow::Output => entry.1 = true,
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
        base.zone,
        "传送带",
        BuildingId::Belt,
        bw,
        bh,
        &factory.belts,
        &mut cell_grid,
        &mut belt_ports,
        &mut issues,
    )?;

    let pipe_cells = validate_path_layer(
        base.zone,
        "管道",
        BuildingId::Pipe,
        bw,
        bh,
        &factory.pipes,
        &mut cell_grid,
        &mut pipe_ports,
        &mut issues,
    )?;

    // 4. 校验阵列区之间完全重合或分离，且阵列区内不得有传送带以外的地面占用。
    validate_formation_zones(&formation_zones, &cell_grid, bw, bh, &mut issues);

    // 5. 校验暗管配对端点、管道物流件上限及基地仓库存取线规则。
    for &[from_pos, to_pos] in &factory.conduits {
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

/// 判断准入口的外部供料是否位于基地边缘，且输入口朝外、输出口朝内。
fn admission_external_source_faces_inward(
    base_width: u16,
    base_height: u16,
    b: &BuildingPlacement,
    def: &BuildingDef,
    mode: BuildingMode,
) -> bool {
    let (fw, fh) = rotate_footprint(def.width as u16, def.height as u16, b.rot);
    let x0 = i32::from(b.pos[0]);
    let y0 = i32::from(b.pos[1]);
    let x1 = x0 + i32::from(fw);
    let y1 = y0 + i32::from(fh);
    let mut outward = Vec::new();
    if y0 == 0 {
        outward.push(Direction::North);
    }
    if x1 == i32::from(base_width) {
        outward.push(Direction::East);
    }
    if y1 == i32::from(base_height) {
        outward.push(Direction::South);
    }
    if x0 == 0 {
        outward.push(Direction::West);
    }
    if outward.is_empty() {
        return false;
    }
    let mut inputs = Vec::new();
    let mut outputs = Vec::new();
    for port in def.ports {
        if port.mode.is_some_and(|req| req != mode) {
            continue;
        }
        let dir = port.dir.rotate_cw(b.rot);
        match port.flow {
            PortFlow::Input | PortFlow::ActivationInput => inputs.push(dir),
            PortFlow::Output => outputs.push(dir),
        }
    }
    outward
        .iter()
        .any(|&dir| inputs.contains(&dir) && outputs.contains(&dir.opposite()))
}

/// 校验单个建筑实例上声明的可选配置字段是否与该建筑原型及当前模式兼容。
fn validate_building_config(
    b: &BuildingPlacement,
    def: &BuildingDef,
    mode: BuildingMode,
    issues: &mut IssueSink,
) {
    let [x, y] = b.pos;

    if b.disabled && !def.can_disable() {
        issues.error(
            IssueCode::Config,
            &[[x, y]],
            format!("{}({x},{y}) 不支持手动关闭开关（disabled）", def.name),
        );
    }
    if b.storage_mode
        && !matches!(
            def.role,
            BuildingRole::Warehouse(WarehouseRole::Stash { .. })
        )
    {
        issues.error(
            IssueCode::Config,
            &[[x, y]],
            format!("{}({x},{y}) 不支持仓储模式开关（storage_mode）", def.name),
        );
    }
    if b.auto_clear
        && !matches!(
            def.role,
            BuildingRole::Reactor {
                auto_clear_blocked_channels: Some(_),
                ..
            }
        )
    {
        issues.error(
            IssueCode::Config,
            &[[x, y]],
            format!(
                "{}({x},{y}) 不支持复数配方阻塞自动清槽开关（auto_clear）",
                def.name
            ),
        );
    }

    if let Some(item) = b.item {
        match def.role {
            BuildingRole::Warehouse(WarehouseRole::Unloader) => {
                if !PortKind::Belt.accepts(CATALOG.item(item).matter()) {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!(
                            "{}({x},{y}) 仅支持出货固态物品，当前配置为「{}」",
                            def.name,
                            CATALOG.item(item).name
                        ),
                    );
                }
            }
            BuildingRole::Logistics {
                channel,
                kind: LogisticsKind::Admission,
                ..
            } => {
                if !channel.accepts(CATALOG.item(item).matter()) {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!(
                            "{}({x},{y}) 过滤物品「{}」与通道形态不匹配",
                            def.name,
                            CATALOG.item(item).name
                        ),
                    );
                }
            }
            _ => {
                issues.error(
                    IssueCode::Config,
                    &[[x, y]],
                    format!("{}({x},{y}) 不支持物品配置（item）", def.name),
                );
            }
        }
    }

    if let Some(rate) = b.rate {
        match def.admission_spec() {
            Some(spec) => {
                if b.item.is_none() {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!("{}({x},{y}) 必须先选择过滤物品才能启用限速", def.name),
                    );
                } else if !spec.accepts_rate(rate) {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!(
                            "{}({x},{y}) 的限速必须为 {}~{} 且为 {} 的倍数",
                            def.name,
                            spec.min_rate_per_min,
                            spec.max_rate_per_min,
                            spec.rate_step_per_min
                        ),
                    );
                }
            }
            None => {
                issues.error(
                    IssueCode::Config,
                    &[[x, y]],
                    format!("{}({x},{y}) 不支持限流速率配置（rate）", def.name),
                );
            }
        }
    }

    if let Some(limit) = b.limit {
        match def.admission_spec() {
            Some(spec) if spec.supports_limit => {
                if b.item.is_none() {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!("{}({x},{y}) 必须先选择过滤物品才能启用定量通行", def.name),
                    );
                } else if limit == 0 {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!("{}({x},{y}) 的定量上限（limit）必须大于 0", def.name),
                    );
                }
            }
            _ => {
                issues.error(
                    IssueCode::Config,
                    &[[x, y]],
                    format!("{}({x},{y}) 不支持定量上限配置（limit）", def.name),
                );
            }
        }
    }

    for (slot_name, &item) in &b.outputs {
        let matched = def.ports.iter().find(|p| {
            p.flow == PortFlow::Output
                && p.mode.is_none_or(|m| m == mode)
                && p.slot == Some(slot_name.as_str())
        });
        match matched {
            None => {
                issues.error(
                    IssueCode::Config,
                    &[[x, y]],
                    format!("{}({x},{y}) 不存在可配置输出口「{slot_name}」", def.name),
                );
            }
            Some(port) if !port.kind.accepts(CATALOG.item(item).matter()) => {
                issues.error(
                    IssueCode::Config,
                    &[[x, y]],
                    format!(
                        "{}({x},{y}) 输出口「{slot_name}」配置的「{}」与端口形态不匹配",
                        def.name,
                        CATALOG.item(item).name
                    ),
                );
            }
            Some(_) => {}
        }
    }

    if !b.formations.is_empty() {
        let max_slots = def
            .ranges
            .iter()
            .filter(|r| matches!(r.effect, RangeEffect::FormationZone { .. }))
            .count();
        if max_slots == 0 {
            issues.error(
                IssueCode::Config,
                &[[x, y]],
                format!("{}({x},{y}) 不支持阵列配置（formations）", def.name),
            );
        } else if b.formations.len() > max_slots {
            issues.error(
                IssueCode::Config,
                &[[x, y]],
                format!(
                    "{}({x},{y}) 阵列配置数量 {} 超出支持上限 {max_slots}",
                    def.name,
                    b.formations.len()
                ),
            );
        }
    }

    if let Some(source_item) = b.source {
        match def.role {
            BuildingRole::Conduit {
                flow: ConduitFlow::Outlet,
                ..
            } => {
                if !PortKind::Pipe.accepts(CATALOG.item(source_item).matter()) {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!(
                            "{}({x},{y}) 外部暗管供料仅支持液/气态，当前配置为「{}」",
                            def.name,
                            CATALOG.item(source_item).name
                        ),
                    );
                }
            }
            BuildingRole::Logistics {
                channel,
                kind: LogisticsKind::Admission,
                ..
            } => {
                if !channel.accepts(CATALOG.item(source_item).matter()) {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!(
                            "{}({x},{y}) 外部供料「{}」与通道形态不匹配",
                            def.name,
                            CATALOG.item(source_item).name
                        ),
                    );
                }
                if b.item.is_none() {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!("{}({x},{y}) 必须先选择过滤物品才能配置外部供料", def.name),
                    );
                } else if b.item != Some(source_item) {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!("{}({x},{y}) 的外部供料物品必须与过滤物品一致", def.name),
                    );
                }
            }
            _ => {
                issues.error(
                    IssueCode::Config,
                    &[[x, y]],
                    format!("{}({x},{y}) 不支持外部供料配置（source）", def.name),
                );
            }
        }
    }

    if b.sink
        && !matches!(
            def.role,
            BuildingRole::Conduit {
                flow: ConduitFlow::Inlet,
                ..
            }
        )
    {
        issues.error(
            IssueCode::Config,
            &[[x, y]],
            format!("{}({x},{y}) 不支持外部排放配置（sink）", def.name),
        );
    }

    if !b.initial_items.is_empty() {
        if !matches!(
            def.role,
            BuildingRole::Machine { .. }
                | BuildingRole::Reactor { .. }
                | BuildingRole::ThermalGenerator { .. }
                | BuildingRole::EnvironmentEmitter
                | BuildingRole::Warehouse(WarehouseRole::Stash { .. } | WarehouseRole::Tank { .. },)
        ) {
            issues.error(
                IssueCode::Config,
                &[[x, y]],
                format!("{}({x},{y}) 不支持预装启动物料（initial_items）", def.name),
            );
        } else {
            for (&item, &count) in &b.initial_items {
                if count == 0 {
                    continue;
                }
                if let Err(reason) =
                    crate::compiler::devices::check_initial_item_acceptance(def, b.mode, item)
                {
                    issues.error(
                        IssueCode::Config,
                        &[[x, y]],
                        format!("{}({x},{y}) {reason}", def.name),
                    );
                }
            }
        }
    }
}

/// 校验基地管道物流件上限以及固定外沿 / 自建组件两类仓库存取线硬约束。
fn validate_base_specs(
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

    // 从全部源桩出发做四邻域 BFS，收集已连通的存取线网格集合。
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

/// 将建筑或路径格写入统一高度占位表；若同格已有高度区间重叠的实体，则记录碰撞错误。
fn try_place_cell(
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

/// 统一校验传送带或高架管道路径段的越界、高度区间碰撞与端点对接情况（支持路径段之间首尾直连）。
#[allow(clippy::too_many_arguments)]
fn validate_path_layer(
    zone: &str,
    label: &'static str,
    tile_kind: BuildingId,
    bw: u16,
    bh: u16,
    segments: &[crate::factory::schema::PathSegment],
    grid: &mut CellOccupancyGrid,
    ports: &mut HashMap<(i32, i32, Direction), (bool, bool)>,
    issues: &mut IssueSink,
) -> Result<usize, SimError> {
    let mut total_cells = 0usize;
    let mut expanded_segments = Vec::with_capacity(segments.len());

    // 1. 展开全部折线、检查越界与高度区间碰撞，并登记各路径段首尾端点以支持路径段首尾互认。
    for (idx, seg) in segments.iter().enumerate() {
        let cells = expand_path(zone, label, idx, &seg.pts)?;
        total_cells += cells.len();
        let subject = format!("第 {idx} 条{label}");
        for &[cx, cy] in &cells {
            if cx >= bw || cy >= bh {
                issues.error(
                    IssueCode::Boundary,
                    &[[cx, cy]],
                    format!("第 {idx} 条{label}格 ({cx},{cy}) 超出基地边界"),
                );
                continue;
            }
            try_place_cell(grid, (cx, cy), tile_kind, [cx, cy], &subject, issues);
        }
        let [sx, sy] = cells[0];
        let [ex, ey] = *cells.last().unwrap();
        ports
            .entry((sx as i32, sy as i32, seg.dir_in))
            .or_insert((false, false))
            .0 = true;
        ports
            .entry((ex as i32, ey as i32, seg.dir_out))
            .or_insert((false, false))
            .1 = true;
        expanded_segments.push((cells[0], *cells.last().unwrap()));
    }

    // 2. 逐段检查首尾对接的相邻格是否存在反向匹配端口。
    for (idx, (seg, &([sx, sy], [ex, ey]))) in
        segments.iter().zip(expanded_segments.iter()).enumerate()
    {
        let (dx, dy) = seg.dir_in.delta();
        let up = (sx as i32 + dx, sy as i32 + dy, seg.dir_in.opposite());
        if !ports.get(&up).is_some_and(|p| p.1) {
            issues.warning(
                IssueCode::Port,
                &[[sx, sy]],
                format!(
                    "第 {idx} 条{label}起点 ({sx},{sy}) 的 {:?} 侧未对接有效输出口",
                    seg.dir_in
                ),
            );
        }
        let (dx, dy) = seg.dir_out.delta();
        let dn = (ex as i32 + dx, ey as i32 + dy, seg.dir_out.opposite());
        if !ports.get(&dn).is_some_and(|p| p.0) {
            issues.warning(
                IssueCode::Port,
                &[[ex, ey]],
                format!(
                    "第 {idx} 条{label}终点 ({ex},{ey}) 的 {:?} 侧未对接有效输入口",
                    seg.dir_out
                ),
            );
        }
    }
    Ok(total_cells)
}
