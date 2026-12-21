//! 地区多基地网格拓扑编译、物流元件展开、桥接双通道解析与端口面贴合连线。

use std::collections::{BTreeMap, HashMap};

use aic_data::{
    BaseAreaDef, BuildingDef, BuildingId, BuildingMode, BuildingRole, CATALOG, Direction,
    FormationPolarity, ItemId, LogisticsKind, PortFlow, RangeMatch, RegionId,
};

use crate::compiler::devices::compile_device;
use crate::compiler::schedule::build_transfer_schedule;
use crate::compiler::schema::{
    ChannelKind, CompiledBaseInfo, CompiledConduitLink, CompiledDevice, CompiledFormationZone,
    CompiledNode, CompiledRegion, DeviceBehavior, Endpoint, LogisticsNodeKind,
};
use crate::error::SimError;
use crate::factory::geometry::WorldRect;
use crate::factory::{
    BaseFactory, BuildingPlacement, PathSegment, collect_power_ranges, expand_path,
    factory_validate, range_matches_footprint, resolve_building_mode,
};

/// 网格端口索引表：键为 `(世界 X, 世界 Y, 朝向)`，值为对应物流或设备端点。
pub(super) type PortMap = HashMap<(i32, i32, Direction), Endpoint>;
/// 阵列区聚合表：键为阵列区矩形 `(x, y, w, h)`，值为投射到此区域的 `(发射设备索引, 明/晦极性)` 列表。
pub(super) type ProjectionBoxMap = BTreeMap<(u16, u16, u16, u16), Vec<(usize, FormationPolarity)>>;

/// 用于在桥接双通道方向推导阶段跟踪每个桥接器的临时记录。
struct ConnectorRecord {
    /// 桥接器所在网格坐标 `[x, y]`。
    pos: [u16; 2],
    /// 所属通道类型（传送带或管道）。
    channel: ChannelKind,
    /// 南北向通道节点索引。
    ns_node: usize,
    /// 东西向通道节点索引。
    ew_node: usize,
}

/// 单座基地在编译期使用的临时端口与空间索引上下文。
pub(super) struct BaseWireContext {
    /// 地面传送带层的输入端点表。
    pub belt_in: PortMap,
    /// 地面传送带层的输出端点表。
    pub belt_out: PortMap,
    /// 高架管道层的输入端点表。
    pub pipe_in: PortMap,
    /// 高架管道层的输出端点表。
    pub pipe_out: PortMap,
    /// 待推导通流方向的十字桥接器记录列表。
    connectors: Vec<ConnectorRecord>,
    /// 暗管端点坐标到设备索引的映射。
    pub conduit_dev_by_pos: HashMap<[u16; 2], usize>,
    /// 气体环境发射器覆盖区域：`(设备索引, 世界矩形, 匹配方式)`。
    pub gas_emitters: Vec<(usize, WorldRect, RangeMatch)>,
    /// 需要判定气体环境覆盖的常规生产机占地：`(设备索引, 左上角, 宽, 高)`。
    pub machine_rects: Vec<(usize, [u16; 2], u16, u16)>,
    /// 按世界坐标矩形聚合的明晦投影区贡献者表。
    pub projection_boxes: ProjectionBoxMap,
    /// 基地内所有地面传送带格槽坐标到全局格槽下标的映射。
    belt_cell_coords: Vec<([u16; 2], usize)>,
    /// 本基地物流节点递增放置序号。
    placement_seq: usize,
}

impl BaseWireContext {
    /// 创建空白的单基地编译上下文。
    fn new() -> Self {
        Self {
            belt_in: HashMap::new(),
            belt_out: HashMap::new(),
            pipe_in: HashMap::new(),
            pipe_out: HashMap::new(),
            connectors: Vec::new(),
            conduit_dev_by_pos: HashMap::new(),
            gas_emitters: Vec::new(),
            machine_rects: Vec::new(),
            projection_boxes: BTreeMap::new(),
            belt_cell_coords: Vec::new(),
            placement_seq: 0,
        }
    }
}

/// 校验并编译同一地区下的一座或多座基地工厂，产出扁平仿真拓扑与调度表。
///
/// 编译流程：
/// 1. 逐座基地执行静态校验、合并冷启动仓库配置，并编译其设备、物流节点与空间关系；
/// 2. 在全地区节点与设备汇总完成后，构建逆拓扑推拉分层调度表与闭环回边补偿表；
/// 3. 汇总取货口索引、热能发电站索引以及发电站连通状态。
pub fn region_compile(
    region: RegionId,
    bases: &[(&BaseAreaDef, &BaseFactory)],
) -> Result<CompiledRegion, SimError> {
    if bases.is_empty() {
        return Err(SimError::EmptyRegionFactory);
    }

    let mut base_infos = Vec::with_capacity(bases.len());
    let mut nodes: Vec<CompiledNode> = Vec::new();
    let mut devices: Vec<CompiledDevice> = Vec::new();
    let mut conduit_links: Vec<CompiledConduitLink> = Vec::new();
    let mut formations: Vec<CompiledFormationZone> = Vec::new();
    let mut initial_warehouse: BTreeMap<ItemId, u64> = BTreeMap::new();
    let mut total_cells: usize = 0;

    // 1. 逐座基地执行静态校验与局部拓扑编译。
    for (base_idx, &(base_def, factory)) in bases.iter().enumerate() {
        let report = factory_validate(base_def, factory)?;
        if !report.is_valid() {
            let first = report
                .errors()
                .first()
                .copied()
                .unwrap_or_default()
                .to_string();
            return Err(SimError::ValidationFailed {
                zone: base_def.zone.to_string(),
                count: report.error_count(),
                first,
            });
        }
        base_infos.push(CompiledBaseInfo {
            zone: base_def.zone.to_string(),
            zone_name: base_def.zone_name.to_string(),
            base_name: base_def.name.to_string(),
            width: report.width,
            height: report.height,
            power_demand: report.power_demand,
            building_counts: report.building_counts,
        });

        // 合并各基地声明的冷启动共享仓库库存（同物品取较大值，避免重复叠加）。
        for (&item, &count) in &factory.initial_warehouse {
            let entry = initial_warehouse.entry(item).or_insert(0);
            *entry = (*entry).max(count);
        }

        base_compile(
            base_idx,
            base_def,
            factory,
            &mut total_cells,
            &mut nodes,
            &mut devices,
            &mut conduit_links,
            &mut formations,
        )?;
    }

    // 2. 基于全地区编译后的有向图构建逆拓扑推拉分层调度表与闭环回边补偿表。
    let (transfer_schedule, cycle_followup_actions) = build_transfer_schedule(&nodes, &devices);

    // 3. 预提取热路径高频遍历的设备索引切片与发电站连通标志。
    let unloader_devices: Vec<usize> = devices
        .iter()
        .enumerate()
        .filter_map(|(i, d)| {
            matches!(
                d.behavior,
                DeviceBehavior::WarehouseUnloader { .. } | DeviceBehavior::ProtocolCore
            )
            .then_some(i)
        })
        .collect();
    let thermal_generators: Vec<usize> = devices
        .iter()
        .enumerate()
        .filter_map(|(i, d)| {
            matches!(d.behavior, DeviceBehavior::ThermalGenerator { .. }).then_some(i)
        })
        .collect();
    let has_connected_thermal_generator = thermal_generators.iter().any(|&i| {
        let d = &devices[i];
        !d.disabled
            && d.ports
                .iter()
                .any(|p| p.flow == PortFlow::Input && p.link.is_some())
    });

    Ok(CompiledRegion {
        region,
        bases: base_infos,
        total_cells,
        nodes,
        devices,
        conduit_links,
        formations,
        initial_warehouse,
        transfer_schedule,
        cycle_followup_actions,
        unloader_devices,
        thermal_generators,
        has_connected_thermal_generator,
    })
}

/// 编译单座基地内的全部建筑、路径段、桥接双通道、端口连线及空间覆盖关系。
#[allow(clippy::too_many_arguments)]
fn base_compile(
    base_idx: usize,
    base_def: &BaseAreaDef,
    factory: &BaseFactory,
    total_cells: &mut usize,
    nodes: &mut Vec<CompiledNode>,
    devices: &mut Vec<CompiledDevice>,
    conduit_links: &mut Vec<CompiledConduitLink>,
    formations: &mut Vec<CompiledFormationZone>,
) -> Result<(), SimError> {
    let mut ctx = BaseWireContext::new();

    // 1. 先编译所有建筑与 1×1 物流功能件（保证功能件获得早于路径段的放置序号）。
    compile_buildings(
        base_idx,
        base_def,
        factory,
        total_cells,
        nodes,
        devices,
        &mut ctx,
    )?;

    // 2. 展开地面传送带与高架管道折线，每条连续路径编译为单个路径段节点。
    compile_path_segments(
        base_idx,
        base_def.zone,
        ChannelKind::Belt,
        &factory.belts,
        total_cells,
        nodes,
        &mut ctx,
    )?;
    compile_path_segments(
        base_idx,
        base_def.zone,
        ChannelKind::Pipe,
        &factory.pipes,
        total_cells,
        nodes,
        &mut ctx,
    )?;

    // 3. 根据相邻端口推导出各十字桥接器南北/东西双通道的实际流向并补注册端口。
    resolve_connector_channels(
        &ctx.connectors,
        &mut ctx.belt_in,
        &mut ctx.belt_out,
        ChannelKind::Belt,
    );
    resolve_connector_channels(
        &ctx.connectors,
        &mut ctx.pipe_in,
        &mut ctx.pipe_out,
        ChannelKind::Pipe,
    );

    // 4. 按坐标与反方向执行两层端口面贴合连线。
    wire_layer_edges(&ctx.belt_out, &ctx.belt_in, nodes, devices);
    wire_layer_edges(&ctx.pipe_out, &ctx.pipe_in, nodes, devices);

    // 5. 绑定协议储存箱出料状态、暗管配对、气体环境覆盖与 5×5 阵列传送带格槽。
    finalize_base_links(base_idx, factory, devices, conduit_links, formations, &ctx);
    Ok(())
}

/// 遍历基地建筑列表，将 1×1 物流功能件编入节点表，其余建筑编入设备表。
fn compile_buildings(
    base_idx: usize,
    base_def: &BaseAreaDef,
    factory: &BaseFactory,
    total_cells: &mut usize,
    nodes: &mut Vec<CompiledNode>,
    devices: &mut Vec<CompiledDevice>,
    ctx: &mut BaseWireContext,
) -> Result<(), SimError> {
    let power_ranges = collect_power_ranges(factory);

    for b in &factory.buildings {
        let mode = resolve_building_mode(base_def.zone, b)?;
        let def = CATALOG.building(b.kind);

        if let BuildingRole::Logistics { channel, kind, .. } = def.role {
            compile_logistics_fitting(
                base_idx,
                b,
                def,
                mode,
                ChannelKind::from_port_kind(channel),
                kind,
                total_cells,
                nodes,
                ctx,
            );
            continue;
        }

        compile_device(base_idx, b, def, mode, &power_ranges, devices, ctx)?;
    }
    Ok(())
}

/// 编译单个 1×1 物流功能件（分流器、汇流器、准入口或十字桥接器）。
#[allow(clippy::too_many_arguments)]
fn compile_logistics_fitting(
    base_idx: usize,
    b: &BuildingPlacement,
    def: &BuildingDef,
    mode: BuildingMode,
    channel: ChannelKind,
    kind: LogisticsKind,
    total_cells: &mut usize,
    nodes: &mut Vec<CompiledNode>,
    ctx: &mut BaseWireContext,
) {
    let (imap, omap) = if channel == ChannelKind::Belt {
        (&mut ctx.belt_in, &mut ctx.belt_out)
    } else {
        (&mut ctx.pipe_in, &mut ctx.pipe_out)
    };
    match kind {
        LogisticsKind::Splitter => {
            let nid = push_single_cell_node(
                nodes,
                total_cells,
                base_idx,
                channel,
                LogisticsNodeKind::Splitter,
                def.id,
                b.pos,
                ctx.placement_seq,
                None,
                None,
                None,
                None,
            );
            ctx.placement_seq += 1;
            if channel == ChannelKind::Belt {
                ctx.belt_cell_coords.push((b.pos, nodes[nid].cell_offset));
            }
            register_fitting_ports(def, b.pos, b.rot, mode, Endpoint::Node(nid), imap, omap);
        }
        LogisticsKind::Converger => {
            let nid = push_single_cell_node(
                nodes,
                total_cells,
                base_idx,
                channel,
                LogisticsNodeKind::Converger,
                def.id,
                b.pos,
                ctx.placement_seq,
                None,
                None,
                None,
                None,
            );
            ctx.placement_seq += 1;
            if channel == ChannelKind::Belt {
                ctx.belt_cell_coords.push((b.pos, nodes[nid].cell_offset));
            }
            register_fitting_ports(def, b.pos, b.rot, mode, Endpoint::Node(nid), imap, omap);
        }
        LogisticsKind::Admission => {
            let nid = push_single_cell_node(
                nodes,
                total_cells,
                base_idx,
                channel,
                LogisticsNodeKind::Admission,
                def.id,
                b.pos,
                ctx.placement_seq,
                b.item,
                b.rate,
                b.limit,
                b.source,
            );
            ctx.placement_seq += 1;
            if channel == ChannelKind::Belt {
                ctx.belt_cell_coords.push((b.pos, nodes[nid].cell_offset));
            }
            register_fitting_ports(def, b.pos, b.rot, mode, Endpoint::Node(nid), imap, omap);
        }
        LogisticsKind::Connector => {
            // 桥接器包含南北、东西两条独立通道，先创建节点，流向在相邻端口注册完成后推导。
            let ns_node = push_single_cell_node(
                nodes,
                total_cells,
                base_idx,
                channel,
                LogisticsNodeKind::ConnectorNs,
                def.id,
                b.pos,
                ctx.placement_seq,
                None,
                None,
                None,
                None,
            );
            ctx.placement_seq += 1;
            let ew_node = push_single_cell_node(
                nodes,
                total_cells,
                base_idx,
                channel,
                LogisticsNodeKind::ConnectorEw,
                def.id,
                b.pos,
                ctx.placement_seq,
                None,
                None,
                None,
                None,
            );
            ctx.placement_seq += 1;
            if channel == ChannelKind::Belt {
                ctx.belt_cell_coords
                    .push((b.pos, nodes[ns_node].cell_offset));
                ctx.belt_cell_coords
                    .push((b.pos, nodes[ew_node].cell_offset));
            }
            ctx.connectors.push(ConnectorRecord {
                pos: b.pos,
                channel,
                ns_node,
                ew_node,
            });
        }
        LogisticsKind::Path => {}
    }
}

/// 将连续折线路径列表编译为路径段节点，并为其分配连续的全局格槽切片。
///
/// 每条连续路径段在图拓扑中只占 1 个节点（计为 1 个阻尼元件），但内部保留全部展开格槽
/// 以精确模拟逐格传输延迟与 5×5 阵列区域内的逐格转化。
fn compile_path_segments(
    base_idx: usize,
    zone: &str,
    channel: ChannelKind,
    segments: &[PathSegment],
    total_cells: &mut usize,
    nodes: &mut Vec<CompiledNode>,
    ctx: &mut BaseWireContext,
) -> Result<(), SimError> {
    let (label, kind) = match channel {
        ChannelKind::Belt => ("传送带", LogisticsNodeKind::BeltSegment),
        ChannelKind::Pipe => ("管道", LogisticsNodeKind::PipeSegment),
    };
    for seg in canonicalize_path_segments(zone, label, segments)? {
        let cells = expand_path(zone, label, 0, &seg.pts)?;
        let cell_offset = *total_cells;
        let cell_len = cells.len();
        *total_cells += cell_len;

        if channel == ChannelKind::Belt {
            for (offset, &coord) in cells.iter().enumerate() {
                ctx.belt_cell_coords.push((coord, cell_offset + offset));
            }
        }

        let start_pos = cells[0];
        let end_pos = *cells.last().unwrap();
        let nid = nodes.len();
        nodes.push(CompiledNode {
            base_idx,
            channel,
            kind,
            building_kind: None,
            start_pos,
            end_pos,
            cell_offset,
            cell_len,
            cell_positions: cells,
            placement_order: ctx.placement_seq,
            item_filter: None,
            rate_limit_per_min: None,
            total_limit: None,
            external_source: None,
            inputs: Vec::new(),
            outputs: Vec::new(),
        });
        ctx.placement_seq += 1;

        let [sx, sy] = start_pos;
        let [ex, ey] = end_pos;
        let (imap, omap) = if channel == ChannelKind::Belt {
            (&mut ctx.belt_in, &mut ctx.belt_out)
        } else {
            (&mut ctx.pipe_in, &mut ctx.pipe_out)
        };
        imap.insert((sx as i32, sy as i32, seg.dir_in), Endpoint::Node(nid));
        omap.insert((ex as i32, ey as i32, seg.dir_out), Endpoint::Node(nid));
    }
    Ok(())
}

/// 将首尾端口贴合的相邻折线路径合并为一条连续路径，返回规范化后的逐格拐点序列。
///
/// 同一物理连续传送带无论被拆成多少个相邻 `PathSegment` 存储，都应只形成一个拓扑节点、
/// 只贡献一跳阻尼。流程：
/// 1. 展开每条路径并登记各入口端口 `(起点坐标, 入向)` 到段下标；
/// 2. 若一段尾格沿出向的相邻格正好是另一段起点，且对端入向相反，则建立前后继关系；
/// 3. 从无前驱的链头依次拼接全部格槽；纯闭环从下标最小的未访问段起环拼接。
fn canonicalize_path_segments(
    zone: &str,
    label: &'static str,
    segments: &[PathSegment],
) -> Result<Vec<PathSegment>, SimError> {
    let mut expanded = Vec::with_capacity(segments.len());
    let mut by_entry = HashMap::with_capacity(segments.len());
    for (idx, seg) in segments.iter().enumerate() {
        let cells = expand_path(zone, label, idx, &seg.pts)?;
        if let Some(&start) = cells.first() {
            by_entry.insert((start, seg.dir_in), idx);
        }
        expanded.push(cells);
    }

    let mut next = vec![None; segments.len()];
    let mut prev = vec![None; segments.len()];
    for (idx, seg) in segments.iter().enumerate() {
        let Some(&tail) = expanded[idx].last() else {
            continue;
        };
        let (dx, dy) = seg.dir_out.delta();
        let (Ok(nx), Ok(ny)) = (
            u16::try_from(i32::from(tail[0]) + dx),
            u16::try_from(i32::from(tail[1]) + dy),
        ) else {
            continue;
        };
        let Some(&target) = by_entry.get(&([nx, ny], seg.dir_out.opposite())) else {
            continue;
        };
        if target == idx || prev[target].is_some() {
            continue;
        }
        next[idx] = Some(target);
        prev[target] = Some(idx);
    }

    let mut merged = Vec::with_capacity(segments.len());
    let mut visited = vec![false; segments.len()];
    for head in (0..segments.len()).filter(|&idx| prev[idx].is_none()) {
        let mut cells = Vec::new();
        let mut cursor = Some(head);
        let mut tail_dir_out = segments[head].dir_out;
        while let Some(idx) = cursor {
            if visited[idx] {
                break;
            }
            visited[idx] = true;
            cells.extend_from_slice(&expanded[idx]);
            tail_dir_out = segments[idx].dir_out;
            cursor = next[idx];
        }
        merged.push(PathSegment {
            dir_in: segments[head].dir_in,
            dir_out: tail_dir_out,
            pts: cells,
        });
    }

    // 剩余未访问段构成纯路径闭环，从最小下标起环拼接。
    for start in 0..segments.len() {
        if visited[start] {
            continue;
        }
        let mut cells = Vec::new();
        let mut cursor = Some(start);
        let mut tail_dir_out = segments[start].dir_out;
        while let Some(idx) = cursor {
            if visited[idx] {
                break;
            }
            visited[idx] = true;
            cells.extend_from_slice(&expanded[idx]);
            tail_dir_out = segments[idx].dir_out;
            cursor = next[idx];
        }
        merged.push(PathSegment {
            dir_in: segments[start].dir_in,
            dir_out: tail_dir_out,
            pts: cells,
        });
    }
    Ok(merged)
}

/// 完成单座基地连线后的二次绑定：暗管配对、气体环境覆盖与阵列投影区。
fn finalize_base_links(
    base_idx: usize,
    factory: &BaseFactory,
    devices: &mut [CompiledDevice],
    conduit_links: &mut Vec<CompiledConduitLink>,
    formations: &mut Vec<CompiledFormationZone>,
    ctx: &BaseWireContext,
) {
    // 1. 将基地内部暗管配对坐标解析为设备索引对，按进出口较小端口数确定单拍吞吐。
    for &[from_pos, to_pos] in &factory.conduits {
        if let (Some(&inlet_device), Some(&outlet_device)) = (
            ctx.conduit_dev_by_pos.get(&from_pos),
            ctx.conduit_dev_by_pos.get(&to_pos),
        ) {
            let max_per_tick = devices[inlet_device]
                .ports
                .len()
                .min(devices[outlet_device].ports.len())
                .max(1) as u32;
            conduit_links.push(CompiledConduitLink {
                inlet_device,
                outlet_device,
                max_per_tick,
            });
        }
    }

    // 3. 为每台常规生产机预计算空间上覆盖它的气体环境发射器索引列表。
    for &(prod_idx, pos, fw, fh) in &ctx.machine_rects {
        let mut covered_by = Vec::new();
        for &(emit_idx, world_rect, rule) in &ctx.gas_emitters {
            if range_matches_footprint(world_rect, rule, pos, fw, fh) {
                covered_by.push(emit_idx);
            }
        }
        if let DeviceBehavior::Machine {
            covering_emitters, ..
        } = &mut devices[prod_idx].behavior
        {
            *covering_emitters = covered_by;
        }
    }

    // 4. 为每个明晦投影区收集落入其矩形内的全部地面传送带格槽下标。
    for (&(rx, ry, rw, rh), contributors) in &ctx.projection_boxes {
        let mut belt_cells = Vec::new();
        for &([nx, ny], cell_idx) in &ctx.belt_cell_coords {
            if nx >= rx && nx < rx + rw && ny >= ry && ny < ry + rh {
                belt_cells.push(cell_idx);
            }
        }
        formations.push(CompiledFormationZone {
            base_idx,
            rect: [rx, ry, rw, rh],
            contributors: contributors.clone(),
            belt_cells,
        });
    }
}

/// 追加一个占 1 格全局格槽的物流功能件节点并返回其节点索引。
#[allow(clippy::too_many_arguments)]
fn push_single_cell_node(
    nodes: &mut Vec<CompiledNode>,
    total_cells: &mut usize,
    base_idx: usize,
    channel: ChannelKind,
    kind: LogisticsNodeKind,
    building_kind: BuildingId,
    pos: [u16; 2],
    placement_order: usize,
    item_filter: Option<ItemId>,
    rate_limit_per_min: Option<u32>,
    total_limit: Option<u32>,
    external_source: Option<ItemId>,
) -> usize {
    let cell_offset = *total_cells;
    *total_cells += 1;
    let nid = nodes.len();
    nodes.push(CompiledNode {
        base_idx,
        channel,
        kind,
        building_kind: Some(building_kind),
        start_pos: pos,
        end_pos: pos,
        cell_offset,
        cell_len: 1,
        cell_positions: vec![pos],
        placement_order,
        item_filter,
        rate_limit_per_min,
        total_limit,
        external_source,
        inputs: Vec::new(),
        outputs: Vec::new(),
    });
    nid
}

/// 将 1×1 物流功能件旋转后的物理端口登记到输入/输出端口索引表。
fn register_fitting_ports(
    def: &BuildingDef,
    pos: [u16; 2],
    rot: u16,
    mode: BuildingMode,
    ep: Endpoint,
    imap: &mut PortMap,
    omap: &mut PortMap,
) {
    let [x0, y0] = pos;
    for port in def.ports {
        if let Some(req_mode) = port.mode
            && req_mode != mode
        {
            continue;
        }
        let rd = port.dir.rotate_cw(rot);
        let key = (x0 as i32, y0 as i32, rd);
        match port.flow {
            PortFlow::Input | PortFlow::ActivationInput => {
                imap.insert(key, ep);
            }
            PortFlow::Output => {
                omap.insert(key, ep);
            }
        }
    }
}

/// 迭代推导十字桥接器南北/东西双通道的实际流向，并向端口表补注册其输入/输出口。
///
/// 采用多轮不动点传播，支持多个连续紧邻串联的桥接器沿链路依次推导出流向。
fn resolve_connector_channels(
    connectors: &[ConnectorRecord],
    in_map: &mut PortMap,
    out_map: &mut PortMap,
    channel: ChannelKind,
) {
    let list: Vec<&ConnectorRecord> = connectors.iter().filter(|c| c.channel == channel).collect();
    if list.is_empty() {
        return;
    }

    let mut ns_dir: Vec<Option<Direction>> = vec![None; list.len()];
    let mut ew_dir: Vec<Option<Direction>> = vec![None; list.len()];

    for _ in 0..=list.len() {
        let mut changed = false;
        for (i, c) in list.iter().enumerate() {
            let x = c.pos[0] as i32;
            let y = c.pos[1] as i32;

            // 推导南北通道流向：北侧有来料或南侧有接料 -> 向南；反之向北。
            if ns_dir[i].is_none() {
                let from_n = out_map.contains_key(&(x, y - 1, Direction::South))
                    || in_map.contains_key(&(x, y + 1, Direction::North));
                let from_s = out_map.contains_key(&(x, y + 1, Direction::North))
                    || in_map.contains_key(&(x, y - 1, Direction::South));
                let resolved = if from_n && !from_s {
                    Some(Direction::South)
                } else if from_s && !from_n {
                    Some(Direction::North)
                } else {
                    None
                };
                if let Some(flow_out) = resolved {
                    ns_dir[i] = Some(flow_out);
                    in_map.insert((x, y, flow_out.opposite()), Endpoint::Node(c.ns_node));
                    out_map.insert((x, y, flow_out), Endpoint::Node(c.ns_node));
                    changed = true;
                }
            }

            // 推导东西通道流向：西侧有来料或东侧有接料 -> 向东；反之向西。
            if ew_dir[i].is_none() {
                let from_w = out_map.contains_key(&(x - 1, y, Direction::East))
                    || in_map.contains_key(&(x + 1, y, Direction::West));
                let from_e = out_map.contains_key(&(x + 1, y, Direction::West))
                    || in_map.contains_key(&(x - 1, y, Direction::East));
                let resolved = if from_w && !from_e {
                    Some(Direction::East)
                } else if from_e && !from_w {
                    Some(Direction::West)
                } else {
                    None
                };
                if let Some(flow_out) = resolved {
                    ew_dir[i] = Some(flow_out);
                    in_map.insert((x, y, flow_out.opposite()), Endpoint::Node(c.ew_node));
                    out_map.insert((x, y, flow_out), Endpoint::Node(c.ew_node));
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
}

/// 按确定的坐标排序遍历单层全部输出口，与相邻反方向输入口建立双向拓扑连边。
fn wire_layer_edges(
    out_map: &PortMap,
    in_map: &PortMap,
    nodes: &mut [CompiledNode],
    devices: &mut [CompiledDevice],
) {
    let mut keys: Vec<(i32, i32, Direction)> = out_map.keys().copied().collect();
    keys.sort_by_key(|&(x, y, d)| (y, x, d as u8));

    for (x, y, dir) in keys {
        let src = out_map[&(x, y, dir)];
        let (dx, dy) = dir.delta();
        let Some(&dst) = in_map.get(&(x + dx, y + dy, dir.opposite())) else {
            continue;
        };
        match src {
            Endpoint::Node(nid) => nodes[nid].outputs.push(dst),
            Endpoint::DevicePort { device, port } => {
                devices[device].ports[port].link = Some(dst);
            }
        }
        match dst {
            Endpoint::Node(nid) => nodes[nid].inputs.push(src),
            Endpoint::DevicePort { device, port } => {
                devices[device].ports[port].link = Some(src);
            }
        }
    }
}
