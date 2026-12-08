//! 多基地网格拓扑编译器（冷路径一次执行）。
//!
//! 将同一地区下的一座或多座 `BaseLayout` 编译为扁平整数索引结构 `CompiledRegion`：
//! - 所有 1 槽物流节点（传送带格、管道格、分流器、汇流器、准入口、桥接器双独立通道）；
//! - 所有状态设备（生产机、多通道反应池、气体散布机、明晦炉/分影明晦炉、热能池、存取口、储存箱、暗管、重建供应端口）；
//! - 预计算的端口有向连线、优先级分组、气体散布覆盖表与 5×5 明/晦/衡阵列投影区。

use std::collections::{BTreeMap, HashMap};

use aic_data::{
    BaseAreaDef, BuildingId, BuildingMode, CATALOG, Direction, ItemId, PortFlow, PortKind,
    ProjectionKind, RecipeId, RegionId,
};

use crate::error::SimError;
use crate::layout::{
    BaseLayout, ReactorOutputs, expand_path, layout_validate, relay_covers_footprint,
    resolve_building_mode, rotate_footprint, rotate_point, rotate_rect,
};

/// 物流通道类型（决定移动周期与层）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelKind {
    /// 传送带通道：周期 4 tick（2.0s = 30/min）。
    Belt,
    /// 管道通道：周期 1 tick（0.5s = 120/min）。
    Pipe,
}

impl ChannelKind {
    /// 2Hz 仿真下的单格移动周期（tick 数）。
    pub const fn period_ticks(self) -> u8 {
        match self {
            Self::Belt => 4,
            Self::Pipe => 1,
        }
    }
}

/// 拓扑有向边端点：1 槽物流节点或设备物理端口。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Endpoint {
    /// 1 槽物流节点索引。
    Node(usize),
    /// 设备物理端口（设备索引 + 端口索引）。
    DevicePort { device: usize, port: usize },
}

/// 带优先级标注的有向物流边。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferEdge {
    /// 对端端点。
    pub target: Endpoint,
    /// 优先级组（数值越大越优先；常规默认 5，协议储存箱→汇流器等高优连接为 9）。
    pub priority: u8,
}

/// 1 槽物流节点类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogisticsNodeKind {
    BeltTile,
    PipeTile,
    Splitter,
    Converger,
    ConnectorNs,
    ConnectorEw,
    Admission,
}

/// 编译后的 1 槽物流节点（零坐标查找热路径）。
#[derive(Debug, Clone)]
pub struct CompiledNode {
    pub base_idx: usize,
    pub pos: [u16; 2],
    pub channel: ChannelKind,
    pub kind: LogisticsNodeKind,
    /// 允许通过的物品过滤（准入口可选）。
    pub item_filter: Option<ItemId>,
    /// 限流速率（个/分钟，准入口可选）。
    pub rate_limit_per_min: Option<u32>,
    /// 定量通行上限（累计放行满该数量后自动关阀，物品准入口可选）。
    pub total_limit: Option<u32>,
    /// 边界外部供料物品（仅基地边界无上游管道的准入口使用）。
    pub external_source: Option<ItemId>,
    /// 上游连入边列表（用于汇流器多入轮询）。
    pub inputs: Vec<TransferEdge>,
    /// 下游连出边列表（用于分流器多出轮询与背压溢出）。
    pub outputs: Vec<TransferEdge>,
}

/// 设备物理端口编译描述。
#[derive(Debug, Clone)]
pub struct CompiledPort {
    pub kind: PortKind,
    pub flow: PortFlow,
    /// 若设置，仅允许该物品通过此输出口（反应池/扩容反应池多产物分口）。
    pub item_filter: Option<ItemId>,
    /// 连接的对端物流节点或直连设备端口。
    pub link: Option<TransferEdge>,
}

/// 编译后的设备功能类别。
#[derive(Debug, Clone)]
pub enum DeviceBehavior {
    /// 常规单通道生产机（自动根据进料与运行模式匹配配方）。
    Production {
        mode: BuildingMode,
        candidate_recipes: Vec<RecipeId>,
        /// 若设备含激活口（如固气/液气转化机），记录所需激活物料。
        activation_item: Option<ItemId>,
        /// 覆盖该设备的气体散布机设备索引列表。
        covering_dispersers: Vec<usize>,
        /// 初始预装底料（用于闭环种植机的启动种子）。
        seed_item: Option<ItemId>,
    },
    /// 反应池 / 扩容反应池（共享缓冲槽 + 多条不重复配方并行通道）。
    Crucible {
        candidate_recipes: Vec<RecipeId>,
        max_channels: usize,
        auto_clear: bool,
        /// 是否存在已连接的输出端口（无输出口且开启 `auto_clear` 时，全阻塞清空会一并销毁池内非配方固体）。
        has_connected_output: bool,
    },
    /// 气体散布机（10s 周期消耗惰气/酸气并向 13×13 范围提供气体环境）。
    GasDisperser,
    /// 明晦炉 / 分影明晦炉（10s 周期消耗息壤气并激活 1~2 处 5×5 投影区）。
    LuminanceForge {
        projections: Vec<ProjectionKind>,
    },
    /// 热能池（燃烧电池或源矿发电）。
    ThermalBank {
        candidate_recipes: Vec<RecipeId>,
    },
    /// 仓库取货口（从地区共享总仓持续拉取指定固体）。
    WarehouseUnloader { item: ItemId },
    /// 仓库存货口（将固体直接写入地区共享总仓）。
    WarehouseLoader,
    /// 协议储存箱（带本地 6×50 缓冲；无线传输模式下通电且开启时自动上传总仓，仓储模式或关闭时不上传）。
    ProtocolStash {
        has_connected_output: bool,
        /// 是否允许周期性无线上传至地区总仓（通电、未关闭且非仓储模式）。
        can_upload: bool,
        /// 任一出口直连汇流器时触发的出口阻尼优先级顺序（从高优到低优的端口索引）。
        damping_priority_ports: Vec<usize>,
        /// 手动预装启动物料（用于仓储模式植物初始化启动箱）。
        seed_item: Option<ItemId>,
    },
    /// 重建供应端口（将终极产物交付至地区重建仓并计入净产出）。
    RebuildingSupplyPort,
    /// 暗管入口（配对时向对应暗管出口传送；未配对且标记 `sink` 时向外排污/泄洪）。
    ConduitInlet { sink: bool },
    /// 暗管出口（配对时从入口接收；未配对且标记 `source` 时从基地外注入流体/气体）。
    ConduitOutlet { source: Option<ItemId> },
    /// 纯结构/供电/存取线基建（不参与物品搬运，仅参与静态统计与耗电）。
    Passive,
}

/// 编译后的运行态设备元数据。
#[derive(Debug, Clone)]
pub struct CompiledDevice {
    pub base_idx: usize,
    pub kind: BuildingId,
    pub pos: [u16; 2],
    pub rot: u16,
    /// 是否处于手动关闭状态（所有设备通用：关闭后停机且不耗电）。
    pub disabled: bool,
    /// 是否接入基地电网（处于任一供电桩 12×12 覆盖区内；若基地未放供电桩则默认通电）。
    pub powered: bool,
    pub ports: Vec<CompiledPort>,
    pub behavior: DeviceBehavior,
}

/// 暗管内部直连配对。
#[derive(Debug, Clone, Copy)]
pub struct CompiledConduitLink {
    pub inlet_device: usize,
    pub outlet_device: usize,
    /// 单 tick（0.5s）最大传送量（单口 1，双口 2）。
    pub max_per_tick: u32,
}

/// 5×5 阵列投影区的合成相位类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormationMode {
    /// 纯明投影阵列（1~4 层：20%/40%/60%/100%）。
    Light,
    /// 纯晦投影阵列（1~4 层：20%/40%/60%/100%）。
    Dark,
    /// 明晦叠加平衡阵列（1~2 层：40%/80%）。
    Equilibrium,
}

/// 单个 5×5 阵列投影区的编译数据。
#[derive(Debug, Clone)]
pub struct CompiledFormationZone {
    pub base_idx: usize,
    pub rect: [u16; 4],
    /// 投射到此区域的 `(明晦炉设备索引, 投影相位)` 列表。
    pub contributors: Vec<(usize, ProjectionKind)>,
    /// 位于该 5×5 区域内的全部地面传送带物流节点索引。
    pub belt_nodes: Vec<usize>,
}

/// 单座基地的编译摘要。
#[derive(Debug, Clone)]
pub struct CompiledBaseInfo {
    pub zone: String,
    pub zone_name: String,
    pub base_name: String,
    pub width: u16,
    pub height: u16,
    pub power_demand: u32,
    pub building_counts: BTreeMap<BuildingId, u32>,
}

/// 编译后的全地区多基地仿真拓扑。
#[derive(Debug, Clone)]
pub struct CompiledRegion {
    pub region: RegionId,
    pub bases: Vec<CompiledBaseInfo>,
    pub nodes: Vec<CompiledNode>,
    pub devices: Vec<CompiledDevice>,
    pub conduit_links: Vec<CompiledConduitLink>,
    pub formations: Vec<CompiledFormationZone>,
}

/// 用于辅助连接桥接器双通道的临时记录。
struct ConnectorRecord {
    pos: [u16; 2],
    channel: ChannelKind,
    ns_node: usize,
    ew_node: usize,
}

/// 校验并编译同一地区下的一座或多座基地布局。
pub fn region_compile(
    region: RegionId,
    bases: &[(&BaseAreaDef, &BaseLayout)],
) -> Result<CompiledRegion, SimError> {
    if bases.is_empty() {
        return Err(SimError::EmptyRegionLayout);
    }

    let mut base_infos = Vec::with_capacity(bases.len());
    let mut nodes: Vec<CompiledNode> = Vec::new();
    let mut devices: Vec<CompiledDevice> = Vec::new();
    let mut conduit_links: Vec<CompiledConduitLink> = Vec::new();
    let mut formations: Vec<CompiledFormationZone> = Vec::new();

    for (base_idx, &(base_def, layout)) in bases.iter().enumerate() {
        let report = layout_validate(base_def, layout)?;
        if !report.is_valid() {
            return Err(SimError::ValidationFailed {
                zone: base_def.zone.to_string(),
                count: report.errors.len(),
                first: report.errors[0].clone(),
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

        base_compile(
            base_idx,
            base_def,
            layout,
            &mut nodes,
            &mut devices,
            &mut conduit_links,
            &mut formations,
        )?;
    }

    Ok(CompiledRegion {
        region,
        bases: base_infos,
        nodes,
        devices,
        conduit_links,
        formations,
    })
}

type ForgeProjectionMap = BTreeMap<(u16, u16, u16, u16), Vec<(usize, ProjectionKind)>>;

fn base_compile(
    base_idx: usize,
    base_def: &BaseAreaDef,
    layout: &BaseLayout,
    nodes: &mut Vec<CompiledNode>,
    devices: &mut Vec<CompiledDevice>,
    conduit_links: &mut Vec<CompiledConduitLink>,
    formations: &mut Vec<CompiledFormationZone>,
) -> Result<(), SimError> {
    // 每层独立记录 (x, y, 朝向) -> Endpoint
    let mut belt_in: HashMap<(i32, i32, Direction), Endpoint> = HashMap::new();
    let mut belt_out: HashMap<(i32, i32, Direction), Endpoint> = HashMap::new();
    let mut pipe_in: HashMap<(i32, i32, Direction), Endpoint> = HashMap::new();
    let mut pipe_out: HashMap<(i32, i32, Direction), Endpoint> = HashMap::new();

    let mut connectors: Vec<ConnectorRecord> = Vec::new();
    let mut conduit_dev_by_pos: HashMap<[u16; 2], usize> = HashMap::new();
    let mut gas_dispersers: Vec<(usize, i32, i32)> = Vec::new();
    let mut prod_device_rects: Vec<(usize, i32, i32, i32, i32)> = Vec::new();
    let mut forge_boxes: ForgeProjectionMap = BTreeMap::new();
    let base_node_start = nodes.len();
    let relays: Vec<[u16; 2]> = layout
        .buildings
        .iter()
        .filter(|b| b.kind == BuildingId::RelayTower)
        .map(|b| b.pos)
        .collect();

    // 1. 实例化所有建筑与 1×1 物流功能件
    for b in &layout.buildings {
        let mode = resolve_building_mode(base_def.zone, b)?;
        let def = CATALOG.building(b.kind);
        let [x0, y0] = b.pos;

        // 1×1 物流功能件编译为 LogisticsNode
        match b.kind {
            BuildingId::BeltSplitter | BuildingId::PipeSplitter => {
                let channel = if b.kind == BuildingId::BeltSplitter {
                    ChannelKind::Belt
                } else {
                    ChannelKind::Pipe
                };
                let idx = nodes.len();
                nodes.push(CompiledNode {
                    base_idx,
                    pos: b.pos,
                    channel,
                    kind: LogisticsNodeKind::Splitter,
                    item_filter: None,
                    rate_limit_per_min: None,
                    total_limit: None,
                    external_source: None,
                    inputs: Vec::new(),
                    outputs: Vec::new(),
                });
                let (imap, omap) = if channel == ChannelKind::Belt {
                    (&mut belt_in, &mut belt_out)
                } else {
                    (&mut pipe_in, &mut pipe_out)
                };
                imap.insert(
                    (x0 as i32, y0 as i32, Direction::North.rotate_cw(b.rot)),
                    Endpoint::Node(idx),
                );
                for d in [Direction::East, Direction::West, Direction::South] {
                    omap.insert(
                        (x0 as i32, y0 as i32, d.rotate_cw(b.rot)),
                        Endpoint::Node(idx),
                    );
                }
                continue;
            }
            BuildingId::BeltConverger | BuildingId::PipeConverger => {
                let channel = if b.kind == BuildingId::BeltConverger {
                    ChannelKind::Belt
                } else {
                    ChannelKind::Pipe
                };
                let idx = nodes.len();
                nodes.push(CompiledNode {
                    base_idx,
                    pos: b.pos,
                    channel,
                    kind: LogisticsNodeKind::Converger,
                    item_filter: None,
                    rate_limit_per_min: None,
                    total_limit: None,
                    external_source: None,
                    inputs: Vec::new(),
                    outputs: Vec::new(),
                });
                let (imap, omap) = if channel == ChannelKind::Belt {
                    (&mut belt_in, &mut belt_out)
                } else {
                    (&mut pipe_in, &mut pipe_out)
                };
                for d in [Direction::North, Direction::East, Direction::West] {
                    imap.insert(
                        (x0 as i32, y0 as i32, d.rotate_cw(b.rot)),
                        Endpoint::Node(idx),
                    );
                }
                omap.insert(
                    (x0 as i32, y0 as i32, Direction::South.rotate_cw(b.rot)),
                    Endpoint::Node(idx),
                );
                continue;
            }
            BuildingId::BeltAdmission | BuildingId::PipeAdmission => {
                let channel = if b.kind == BuildingId::BeltAdmission {
                    ChannelKind::Belt
                } else {
                    ChannelKind::Pipe
                };
                let idx = nodes.len();
                nodes.push(CompiledNode {
                    base_idx,
                    pos: b.pos,
                    channel,
                    kind: LogisticsNodeKind::Admission,
                    item_filter: b.item,
                    rate_limit_per_min: b.rate,
                    total_limit: b.limit,
                    external_source: b.source,
                    inputs: Vec::new(),
                    outputs: Vec::new(),
                });
                let (imap, omap) = if channel == ChannelKind::Belt {
                    (&mut belt_in, &mut belt_out)
                } else {
                    (&mut pipe_in, &mut pipe_out)
                };
                imap.insert(
                    (x0 as i32, y0 as i32, Direction::North.rotate_cw(b.rot)),
                    Endpoint::Node(idx),
                );
                omap.insert(
                    (x0 as i32, y0 as i32, Direction::South.rotate_cw(b.rot)),
                    Endpoint::Node(idx),
                );
                continue;
            }
            BuildingId::BeltConnector | BuildingId::PipeConnector => {
                let channel = if b.kind == BuildingId::BeltConnector {
                    ChannelKind::Belt
                } else {
                    ChannelKind::Pipe
                };
                let ns_idx = nodes.len();
                nodes.push(CompiledNode {
                    base_idx,
                    pos: b.pos,
                    channel,
                    kind: LogisticsNodeKind::ConnectorNs,
                    item_filter: None,
                    rate_limit_per_min: None,
                    total_limit: None,
                    external_source: None,
                    inputs: Vec::new(),
                    outputs: Vec::new(),
                });
                let ew_idx = nodes.len();
                nodes.push(CompiledNode {
                    base_idx,
                    pos: b.pos,
                    channel,
                    kind: LogisticsNodeKind::ConnectorEw,
                    item_filter: None,
                    rate_limit_per_min: None,
                    total_limit: None,
                    external_source: None,
                    inputs: Vec::new(),
                    outputs: Vec::new(),
                });
                connectors.push(ConnectorRecord {
                    pos: b.pos,
                    channel,
                    ns_node: ns_idx,
                    ew_node: ew_idx,
                });
                continue;
            }
            _ => {}
        }

        // 编译状态设备
        let dev_idx = devices.len();
        let mut ports = Vec::new();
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
            let item_filter = resolve_port_output_filter(b.kind, port.kind, port.flow, port.y, b.outputs.as_ref());
            let port_idx = ports.len();
            ports.push(CompiledPort {
                kind: port.kind,
                flow: port.flow,
                item_filter,
                link: None,
            });
            let ep = Endpoint::DevicePort {
                device: dev_idx,
                port: port_idx,
            };
            let key = ((x0 + rx) as i32, (y0 + ry) as i32, rd);
            match (port.kind, port.flow) {
                (PortKind::Belt, PortFlow::Input | PortFlow::ActivationInput) => {
                    belt_in.insert(key, ep);
                }
                (PortKind::Belt, PortFlow::Output) => {
                    belt_out.insert(key, ep);
                }
                (PortKind::Pipe, PortFlow::Input | PortFlow::ActivationInput) => {
                    pipe_in.insert(key, ep);
                }
                (PortKind::Pipe, PortFlow::Output) => {
                    pipe_out.insert(key, ep);
                }
            }
        }

        let (fw, fh) = rotate_footprint(def.width as u16, def.height as u16, b.rot);
        let powered = relays.is_empty()
            || relays
                .iter()
                .any(|&rp| relay_covers_footprint(rp, b.pos, fw, fh));

        let behavior = match b.kind {
            BuildingId::WarehouseUnloader => DeviceBehavior::WarehouseUnloader {
                item: b.item.unwrap_or(ItemId::OriginiumOre),
            },
            BuildingId::WarehouseLoader => DeviceBehavior::WarehouseLoader,
            BuildingId::ProtocolStash => DeviceBehavior::ProtocolStash {
                has_connected_output: false,
                can_upload: powered && !b.disabled && !b.storage_mode,
                damping_priority_ports: Vec::new(),
                seed_item: b.item,
            },
            BuildingId::RebuildingSupplyPort => DeviceBehavior::RebuildingSupplyPort,
            BuildingId::ConduitInlet | BuildingId::ConduitInletManifold => {
                conduit_dev_by_pos.insert(b.pos, dev_idx);
                DeviceBehavior::ConduitInlet { sink: b.sink }
            }
            BuildingId::ConduitOutlet | BuildingId::ConduitOutletManifold => {
                conduit_dev_by_pos.insert(b.pos, dev_idx);
                DeviceBehavior::ConduitOutlet { source: b.source }
            }
            BuildingId::GasDispersingUnit => {
                gas_dispersers.push((dev_idx, x0 as i32, y0 as i32));
                DeviceBehavior::GasDisperser
            }
            BuildingId::ForgeOfLuminance | BuildingId::ForgeOfLuminanceBipolar => {
                let local_rects: &[(i32, i32, i32, i32)] = if b.kind == BuildingId::ForgeOfLuminance {
                    &[(9, 0, 5, 5)]
                } else {
                    &[(9, 0, 5, 5), (0, 9, 5, 5)]
                };
                for (&(lx, ly, rw, rh), &proj) in local_rects.iter().zip(b.projections.iter()) {
                    let (rx, ry, nw, nh) = rotate_rect(lx, ly, rw, rh, 5, 5, b.rot);
                    let wx = x0 as i32 + rx;
                    let wy = y0 as i32 + ry;
                    if wx >= 0 && wy >= 0 {
                        forge_boxes
                            .entry((wx as u16, wy as u16, nw as u16, nh as u16))
                            .or_default()
                            .push((dev_idx, proj));
                    }
                }
                DeviceBehavior::LuminanceForge {
                    projections: b.projections.clone(),
                }
            }
            BuildingId::ThermalBank => {
                let candidate_recipes = recipes_for_device(b.kind, mode);
                DeviceBehavior::ThermalBank { candidate_recipes }
            }
            BuildingId::ReactorCrucible | BuildingId::ReactorCrucibleExpanded => {
                let candidate_recipes = recipes_for_device(b.kind, mode);
                let max_channels = if b.kind == BuildingId::ReactorCrucibleExpanded {
                    8
                } else {
                    5
                };
                DeviceBehavior::Crucible {
                    candidate_recipes,
                    max_channels,
                    auto_clear: b.auto_clear || def.overflow == aic_data::OverflowPolicy::AutoClear,
                    has_connected_output: false,
                }
            }
            BuildingId::ProtocolCore
            | BuildingId::WarehouseBusSource
            | BuildingId::WarehouseBusSegment
            | BuildingId::RelayTower => DeviceBehavior::Passive,
            _ => {
                let candidate_recipes = recipes_for_device(b.kind, mode);
                if candidate_recipes.is_empty() {
                    DeviceBehavior::Passive
                } else {
                    let activation_item = candidate_recipes
                        .iter()
                        .find_map(|&rid| CATALOG.recipe(rid).activation_inputs.first().map(|a| a.item));
                    let (fw, fh) = rotate_footprint(def.width as u16, def.height as u16, b.rot);
                    prod_device_rects.push((dev_idx, x0 as i32, y0 as i32, fw as i32, fh as i32));
                    DeviceBehavior::Production {
                        mode,
                        candidate_recipes,
                        activation_item,
                        covering_dispersers: Vec::new(),
                        seed_item: b.item,
                    }
                }
            }
        };

        devices.push(CompiledDevice {
            base_idx,
            kind: b.kind,
            pos: b.pos,
            rot: b.rot,
            disabled: b.disabled,
            powered,
            ports,
            behavior,
        });
    }

    // 2. 展开传送带与管道折线为 1 槽节点序列，并注册起点入面与终点出面
    for (seg_idx, seg) in layout.belts.iter().enumerate() {
        let cells = expand_path(base_def.zone, "传送带", seg_idx, &seg.pts)?;
        let first_idx = nodes.len();
        for &cell in &cells {
            nodes.push(CompiledNode {
                base_idx,
                pos: cell,
                channel: ChannelKind::Belt,
                kind: LogisticsNodeKind::BeltTile,
                item_filter: None,
                rate_limit_per_min: None,
                total_limit: None,
                external_source: None,
                inputs: Vec::new(),
                outputs: Vec::new(),
            });
        }
        // 段内逐格直连
        for offset in 0..cells.len().saturating_sub(1) {
            let a = first_idx + offset;
            let b = first_idx + offset + 1;
            nodes[a].outputs.push(TransferEdge {
                target: Endpoint::Node(b),
                priority: 5,
            });
            nodes[b].inputs.push(TransferEdge {
                target: Endpoint::Node(a),
                priority: 5,
            });
        }
        let [sx, sy] = cells[0];
        let [ex, ey] = *cells.last().unwrap();
        belt_in.insert((sx as i32, sy as i32, seg.dir_in), Endpoint::Node(first_idx));
        belt_out.insert(
            (ex as i32, ey as i32, seg.dir_out),
            Endpoint::Node(first_idx + cells.len() - 1),
        );
    }

    for (seg_idx, seg) in layout.pipes.iter().enumerate() {
        let cells = expand_path(base_def.zone, "管道", seg_idx, &seg.pts)?;
        let first_idx = nodes.len();
        for &cell in &cells {
            nodes.push(CompiledNode {
                base_idx,
                pos: cell,
                channel: ChannelKind::Pipe,
                kind: LogisticsNodeKind::PipeTile,
                item_filter: None,
                rate_limit_per_min: None,
                total_limit: None,
                external_source: None,
                inputs: Vec::new(),
                outputs: Vec::new(),
            });
        }
        for offset in 0..cells.len().saturating_sub(1) {
            let a = first_idx + offset;
            let b = first_idx + offset + 1;
            nodes[a].outputs.push(TransferEdge {
                target: Endpoint::Node(b),
                priority: 5,
            });
            nodes[b].inputs.push(TransferEdge {
                target: Endpoint::Node(a),
                priority: 5,
            });
        }
        let [sx, sy] = cells[0];
        let [ex, ey] = *cells.last().unwrap();
        pipe_in.insert((sx as i32, sy as i32, seg.dir_in), Endpoint::Node(first_idx));
        pipe_out.insert(
            (ex as i32, ey as i32, seg.dir_out),
            Endpoint::Node(first_idx + cells.len() - 1),
        );
    }

    // 3. 解析桥接器（十字交叉器）NS / EW 双独立通道流向（支持连续多格相邻桥接器自动传播）
    resolve_connector_channels(&connectors, &mut belt_in, &mut belt_out, ChannelKind::Belt);
    resolve_connector_channels(&connectors, &mut pipe_in, &mut pipe_out, ChannelKind::Pipe);

    // 4. 按面贴合规则一次性建立全基地有向边
    wire_layer_edges(&belt_out, &belt_in, nodes, devices);
    wire_layer_edges(&pipe_out, &pipe_in, nodes, devices);

    // 5. 校准协议储存箱出口阻尼优先级与反应池输出口连接状态
    for dev in devices.iter_mut() {
        if dev.base_idx != base_idx {
            continue;
        }
        match &mut dev.behavior {
            DeviceBehavior::ProtocolStash {
                has_connected_output,
                damping_priority_ports,
                ..
            } => {
                let mut connected_ports: Vec<(usize, Endpoint)> = Vec::new();
                let mut triggers_priority = false;
                for (port_idx, port) in dev.ports.iter().enumerate() {
                    if port.flow == PortFlow::Output
                        && let Some(edge) = port.link
                    {
                        connected_ports.push((port_idx, edge.target));
                        if let Endpoint::Node(nid) = edge.target
                            && nodes[nid].kind == LogisticsNodeKind::Converger
                        {
                            triggers_priority = true;
                        }
                    }
                }
                *has_connected_output = !connected_ports.is_empty();
                // 只要有任一输出口直连汇流器，即按「线路物流元件数（阻尼）→ 先放元件优先于后拉传送带 → 节点序」排序
                if triggers_priority && connected_ports.len() > 1 {
                    connected_ports.sort_by_key(|&(_, target)| {
                        let damping = compute_path_damping(target, nodes);
                        let (is_tile, order) = match target {
                            Endpoint::Node(nid) => {
                                let tile = matches!(
                                    nodes[nid].kind,
                                    LogisticsNodeKind::BeltTile | LogisticsNodeKind::PipeTile
                                );
                                (tile, nid)
                            }
                            Endpoint::DevicePort { device, .. } => (false, device),
                        };
                        (damping, is_tile, order)
                    });
                    *damping_priority_ports =
                        connected_ports.into_iter().map(|(p, _)| p).collect();
                }
            }
            DeviceBehavior::Crucible {
                has_connected_output,
                ..
            } => {
                *has_connected_output = dev
                    .ports
                    .iter()
                    .any(|p| p.flow == PortFlow::Output && p.link.is_some());
            }
            _ => {}
        }
    }

    // 6. 建立内部暗管配对
    for &[from_pos, to_pos] in &layout.conduits {
        if let (Some(&inlet_device), Some(&outlet_device)) = (
            conduit_dev_by_pos.get(&from_pos),
            conduit_dev_by_pos.get(&to_pos),
        ) {
            let max_per_tick = if devices[inlet_device].kind == BuildingId::ConduitInletManifold
                && devices[outlet_device].kind == BuildingId::ConduitOutletManifold
            {
                2
            } else {
                1
            };
            conduit_links.push(CompiledConduitLink {
                inlet_device,
                outlet_device,
                max_per_tick,
            });
        }
    }

    // 7. 预计算气体散布机 13×13 覆盖关系
    for &(prod_idx, mx, my, mw, mh) in &prod_device_rects {
        let mut covered_by = Vec::new();
        for &(disp_idx, gx, gy) in &gas_dispersers {
            let rx0 = gx - 5;
            let ry0 = gy - 5;
            let rx1 = rx0 + 13;
            let ry1 = ry0 + 13;
            if mx >= rx0 && my >= ry0 && mx + mw <= rx1 && my + mh <= ry1 {
                covered_by.push(disp_idx);
            }
        }
        if let DeviceBehavior::Production {
            covering_dispersers,
            ..
        } = &mut devices[prod_idx].behavior
        {
            *covering_dispersers = covered_by;
        }
    }

    // 8. 预计算 5×5 明/晦/衡阵列区域内的全部地面传送带节点
    for ((rx, ry, rw, rh), contributors) in forge_boxes {
        let mut belt_nodes = Vec::new();
        for (idx, node) in nodes.iter().enumerate().skip(base_node_start) {
            if node.base_idx == base_idx && node.channel == ChannelKind::Belt {
                let [nx, ny] = node.pos;
                if nx >= rx && nx < rx + rw && ny >= ry && ny < ry + rh {
                    belt_nodes.push(idx);
                }
            }
        }
        formations.push(CompiledFormationZone {
            base_idx,
            rect: [rx, ry, rw, rh],
            contributors,
            belt_nodes,
        });
    }

    Ok(())
}

/// 解析桥接器 NS 与 EW 两条正交独立通道的实际流向，并将其注册到面映射表。
fn resolve_connector_channels(
    connectors: &[ConnectorRecord],
    in_map: &mut HashMap<(i32, i32, Direction), Endpoint>,
    out_map: &mut HashMap<(i32, i32, Direction), Endpoint>,
    channel: ChannelKind,
) {
    let list: Vec<&ConnectorRecord> = connectors
        .iter()
        .filter(|c| c.channel == channel)
        .collect();
    if list.is_empty() {
        return;
    }

    // 多轮传播，支持相邻连续多个桥接器串联
    let mut ns_dir: Vec<Option<Direction>> = vec![None; list.len()];
    let mut ew_dir: Vec<Option<Direction>> = vec![None; list.len()];

    for _ in 0..=list.len() {
        let mut changed = false;
        for (i, c) in list.iter().enumerate() {
            let x = c.pos[0] as i32;
            let y = c.pos[1] as i32;

            // NS 轴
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

            // EW 轴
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

/// 按邻格贴合规则连接 `out_map` 与 `in_map`。
fn wire_layer_edges(
    out_map: &HashMap<(i32, i32, Direction), Endpoint>,
    in_map: &HashMap<(i32, i32, Direction), Endpoint>,
    nodes: &mut [CompiledNode],
    devices: &mut [CompiledDevice],
) {
    // 排序键以保证连线顺序完全确定，消除 HashMap 随机迭代导致的轮询差异
    let mut keys: Vec<(i32, i32, Direction)> = out_map.keys().copied().collect();
    keys.sort_by_key(|&(x, y, d)| (y, x, d as u8));

    for (x, y, dir) in keys {
        let src = out_map[&(x, y, dir)];
        let (dx, dy) = dir.delta();
        let Some(&dst) = in_map.get(&(x + dx, y + dy, dir.opposite())) else {
            continue;
        };
        let priority = 5;
        match src {
            Endpoint::Node(nid) => {
                nodes[nid].outputs.push(TransferEdge {
                    target: dst,
                    priority,
                });
            }
            Endpoint::DevicePort { device, port } => {
                devices[device].ports[port].link = Some(TransferEdge {
                    target: dst,
                    priority,
                });
            }
        }
        match dst {
            Endpoint::Node(nid) => {
                nodes[nid].inputs.push(TransferEdge {
                    target: src,
                    priority,
                });
            }
            Endpoint::DevicePort { device, port } => {
                devices[device].ports[port].link = Some(TransferEdge {
                    target: src,
                    priority,
                });
            }
        }
    }
}

/// 收集指定设备与运行模式下可执行的全部配方（环境需求配方排在无环境需求配方前，确保优先匹配）。
fn recipes_for_device(kind: BuildingId, mode: BuildingMode) -> Vec<RecipeId> {
    let mut list: Vec<RecipeId> = CATALOG
        .recipes()
        .filter(|r| {
            r.buildings.contains(&kind)
                && r.building_mode.is_none_or(|req| req == mode)
                && !matches!(
                    r.kind,
                    aic_data::RecipeKind::Extraction
                        | aic_data::RecipeKind::Formation
                        | aic_data::RecipeKind::EnvironmentMaintenance
                )
        })
        .map(|r| r.id)
        .collect();
    // 优先尝试带环境条件与多输入的配方，避免低阶子集配方抢占匹配
    list.sort_by(|&a, &b| {
        let ra = CATALOG.recipe(a);
        let rb = CATALOG.recipe(b);
        rb.environment
            .is_some()
            .cmp(&ra.environment.is_some())
            .then_with(|| rb.inputs.len().cmp(&ra.inputs.len()))
    });
    list
}

/// 计算从设备某输出口出发，沿单链到达下一个非物流建筑所经过的物流元件数（阻尼值）。
///
/// 普通传送带/管道格不计入阻尼；汇流器、分流器、桥接器与准入口各计 1 点阻尼。
fn compute_path_damping(start: Endpoint, nodes: &[CompiledNode]) -> u32 {
    let mut cur = match start {
        Endpoint::Node(nid) => nid,
        Endpoint::DevicePort { .. } => return 0,
    };
    let mut damping = 0u32;
    for _ in 0..256 {
        let n = &nodes[cur];
        if !matches!(
            n.kind,
            LogisticsNodeKind::BeltTile | LogisticsNodeKind::PipeTile
        ) {
            damping += 1;
        }
        if n.outputs.len() != 1 {
            break;
        }
        match n.outputs[0].target {
            Endpoint::Node(next) => cur = next,
            Endpoint::DevicePort { .. } => break,
        }
    }
    damping
}

/// 映射反应池/扩容反应池输出口的指定产物过滤器（本地 `y=1` 为 `fluid_b`，`y=3` 为 `fluid_a`）。
fn resolve_port_output_filter(
    kind: BuildingId,
    port_kind: PortKind,
    flow: PortFlow,
    local_y: u8,
    outputs: Option<&ReactorOutputs>,
) -> Option<ItemId> {
    if flow != PortFlow::Output {
        return None;
    }
    let ro = outputs?;
    if !matches!(
        kind,
        BuildingId::ReactorCrucible | BuildingId::ReactorCrucibleExpanded
    ) {
        return None;
    }
    match port_kind {
        PortKind::Belt => ro.solid,
        PortKind::Pipe => match local_y {
            1 => ro.fluid_b,
            3 => ro.fluid_a,
            _ => None,
        },
    }
}
