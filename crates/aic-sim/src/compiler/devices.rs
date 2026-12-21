//! 常规建筑与状态设备的编译期实例化、行为原型映射与配方白名单构建。

use std::collections::BTreeMap;

use aic_data::{
    BuildingDef, BuildingId, BuildingMode, BuildingRole, CATALOG, ConduitFlow, FormationPolarity,
    ItemId, ItemMatter, PortFlow, PortKind, REBUILDING_SUPPLY_CYCLE_SECS,
    REBUILDING_SUPPLY_ITEM_CAPACITY, REBUILDING_SUPPLY_QUOTAS, RangeEffect, RecipeId,
    WarehouseRole,
};

use crate::SimError;
use crate::compiler::schema::{CompiledDevice, CompiledPort, DeviceBehavior, Endpoint};
use crate::compiler::wiring::BaseWireContext;
use crate::factory::{
    BuildingPlacement, WorldRect, range_matches_footprint, range_world_rect, rotate_footprint,
    rotate_point,
};
use crate::world::{ACTIVATION_BUFFER_CAP, ItemBuffer, SlotLimit, TICKS_PER_SEC};

/// 编译单个非物流功能件建筑：展开物理端口、判定供电覆盖并生成设备行为原型。
#[allow(clippy::too_many_arguments)]
pub(super) fn compile_device(
    base_idx: usize,
    placement: &BuildingPlacement,
    def: &BuildingDef,
    mode: BuildingMode,
    power_ranges: &[(WorldRect, aic_data::RangeMatch)],
    devices: &mut Vec<CompiledDevice>,
    ctx: &mut BaseWireContext,
) -> Result<(), SimError> {
    let dev_idx = devices.len();
    let [x0, y0] = placement.pos;

    // 1. 展开当前运行模式下生效的物理端口，并按通道与流向登记到基地端口索引表。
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
            placement.rot,
        );
        let rd = port.dir.rotate_cw(placement.rot);
        let item_filter = resolve_port_output_filter(port.flow, port.slot, &placement.outputs);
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
                ctx.belt_in.insert(key, ep);
            }
            (PortKind::Belt, PortFlow::Output) => {
                ctx.belt_out.insert(key, ep);
            }
            (PortKind::Pipe, PortFlow::Input | PortFlow::ActivationInput) => {
                ctx.pipe_in.insert(key, ep);
            }
            (PortKind::Pipe, PortFlow::Output) => {
                ctx.pipe_out.insert(key, ep);
            }
        }
    }

    // 2. 结合旋转后占地判断该设备是否落入本基地任一供电覆盖范围。
    let (fw, fh) = rotate_footprint(def.width as u16, def.height as u16, placement.rot);
    let in_power_range = power_ranges.is_empty()
        || power_ranges
            .iter()
            .any(|&(rect, rule)| range_matches_footprint(rect, rule, placement.pos, fw, fh));

    // 3. 按建筑原型构建运行态行为，并收集空间场/暗管索引供后续绑定。
    let behavior =
        compile_device_behavior(dev_idx, placement, def, mode, fw, fh, in_power_range, ctx)?;
    let initial_items: Vec<(ItemId, u32)> = placement
        .initial_items
        .iter()
        .map(|(&it, &cnt)| (it, cnt))
        .collect();

    devices.push(CompiledDevice {
        base_idx,
        kind: placement.kind,
        pos: placement.pos,
        rot: placement.rot,
        disabled: placement.disabled,
        requires_grid: def.power.requires_grid(),
        in_power_range,
        initial_items,
        ports,
        behavior,
    });
    Ok(())
}

/// 根据建筑静态原型确定协议储存箱或流体/气体储罐可接收的物品物态。
pub(crate) fn stash_accepted_matter(def: &BuildingDef) -> Option<ItemMatter> {
    match def.role {
        BuildingRole::Warehouse(WarehouseRole::Stash { .. }) => Some(ItemMatter::Solid),
        BuildingRole::Warehouse(WarehouseRole::Tank { .. }) => {
            if def.modes.contains(&BuildingMode::Liquid) {
                Some(ItemMatter::Liquid)
            } else if def.modes.contains(&BuildingMode::Gas) {
                Some(ItemMatter::Gas)
            } else {
                Some(ItemMatter::Solid)
            }
        }
        _ => None,
    }
}

/// 根据建筑静态原型 `BuildingRole` 生成运行态 `DeviceBehavior`，并登记其空间覆盖或暗管位置。
#[allow(clippy::too_many_arguments)]
fn compile_device_behavior(
    dev_idx: usize,
    b: &BuildingPlacement,
    def: &BuildingDef,
    mode: BuildingMode,
    fw: u16,
    fh: u16,
    in_power_range: bool,
    ctx: &mut BaseWireContext,
) -> Result<DeviceBehavior, SimError> {
    let behavior = match def.role {
        BuildingRole::Warehouse(WarehouseRole::Unloader) => {
            DeviceBehavior::WarehouseUnloader { item: b.item }
        }
        BuildingRole::Warehouse(WarehouseRole::Loader) => DeviceBehavior::WarehouseLoader,
        BuildingRole::Warehouse(WarehouseRole::Stash {
            slot_count,
            slot_cap,
            upload_interval_secs,
        }) => DeviceBehavior::ProtocolStash {
            accepted_matter: stash_accepted_matter(def).unwrap_or(ItemMatter::Solid),
            can_upload: in_power_range && !b.disabled && !b.storage_mode,
            slot_count: usize::from(slot_count),
            slot_cap,
            upload_interval_ticks: u64::from(upload_interval_secs) * TICKS_PER_SEC,
        },
        BuildingRole::Warehouse(WarehouseRole::Tank { capacity }) => {
            let accepted_matter = stash_accepted_matter(def).unwrap_or(ItemMatter::Solid);
            DeviceBehavior::ProtocolStash {
                accepted_matter,
                can_upload: false,
                slot_count: 1,
                slot_cap: capacity,
                upload_interval_ticks: 0,
            }
        }
        BuildingRole::RebuildingSupply => DeviceBehavior::RebuildingSupplyPort {
            item_capacity: REBUILDING_SUPPLY_ITEM_CAPACITY,
            cycle_ticks: u64::from(REBUILDING_SUPPLY_CYCLE_SECS) * TICKS_PER_SEC,
            quotas: REBUILDING_SUPPLY_QUOTAS,
        },
        BuildingRole::Warehouse(WarehouseRole::Core) => DeviceBehavior::ProtocolCore,
        BuildingRole::Infrastructure
        | BuildingRole::Extractor
        | BuildingRole::VirtualFormation
        | BuildingRole::Logistics { .. }
        | BuildingRole::Warehouse(WarehouseRole::BusSource | WarehouseRole::BusSegment) => {
            DeviceBehavior::Passive
        }
        BuildingRole::Conduit {
            flow: ConduitFlow::Inlet,
            capacity,
        } => {
            ctx.conduit_dev_by_pos.insert(b.pos, dev_idx);
            DeviceBehavior::ConduitInlet {
                sink: b.sink,
                capacity,
            }
        }
        BuildingRole::Conduit {
            flow: ConduitFlow::Outlet,
            capacity,
        } => {
            ctx.conduit_dev_by_pos.insert(b.pos, dev_idx);
            DeviceBehavior::ConduitOutlet {
                source: b.source,
                capacity,
            }
        }
        BuildingRole::EnvironmentEmitter => {
            // 气体环境发射器只登记气体环境范围。
            for range in def.ranges {
                let world_rect = range_world_rect(b.pos, def.width, def.height, b.rot, range.rect);
                if matches!(range.effect, RangeEffect::GasField) {
                    ctx.gas_emitters
                        .push((dev_idx, world_rect, range.match_rule));
                }
            }
            let maintenance_recipes = environment_maintenance_recipes_for_device(b.kind, mode);
            let accepted_gases = input_whitelist(&maintenance_recipes);
            DeviceBehavior::EnvironmentEmitter {
                maintenance_recipes,
                accepted_gases,
            }
        }
        BuildingRole::FormationEmitter => {
            // 明晦炉登记固定阵列区；极性由炉体配置决定，缺省按明。
            for range in def.ranges {
                let world_rect = range_world_rect(b.pos, def.width, def.height, b.rot, range.rect);
                if let RangeEffect::FormationZone { slot } = range.effect {
                    let polarity = b
                        .formations
                        .get(usize::from(slot))
                        .copied()
                        .unwrap_or(FormationPolarity::Light);
                    if world_rect.0 >= 0 && world_rect.1 >= 0 {
                        ctx.projection_boxes
                            .entry((
                                world_rect.0 as u16,
                                world_rect.1 as u16,
                                world_rect.2 as u16,
                                world_rect.3 as u16,
                            ))
                            .or_default()
                            .push((dev_idx, polarity));
                    }
                }
            }
            let maintenance_recipes = formation_maintenance_recipes_for_device(b.kind, mode);
            let accepted_gases = input_whitelist(&maintenance_recipes);
            DeviceBehavior::FormationEmitter {
                maintenance_recipes,
                accepted_gases,
            }
        }
        BuildingRole::ThermalGenerator { slot_cap } => {
            let candidate_recipes = recipes_for_device(b.kind, mode);
            let accepted_fuels = input_whitelist(&candidate_recipes);
            DeviceBehavior::ThermalGenerator {
                candidate_recipes,
                accepted_fuels,
                slot_cap,
            }
        }
        BuildingRole::Reactor {
            slot_cap,
            shared_slots,
            auto_clear_blocked_channels,
        } => {
            let candidate_recipes = recipes_for_device(b.kind, mode);
            let accepted_pipe_inputs = input_whitelist(&candidate_recipes);
            DeviceBehavior::Reactor {
                candidate_recipes,
                accepted_pipe_inputs,
                slot_cap,
                shared_slots: usize::from(shared_slots),
                auto_clear_blocked_channels: b
                    .auto_clear
                    .then_some(auto_clear_blocked_channels)
                    .flatten()
                    .map(usize::from),
            }
        }
        BuildingRole::Machine { slot_cap, .. } => {
            let candidate_recipes = recipes_for_device(b.kind, mode);
            if candidate_recipes.is_empty() {
                DeviceBehavior::Passive
            } else {
                let slot_layout =
                    def.machine_slot_layout(mode)
                        .ok_or(SimError::MissingMachineSlotLayout {
                            building: def.id,
                            mode,
                        })?;
                let accepted_inputs = input_whitelist(&candidate_recipes);
                let activation = candidate_recipes.iter().find_map(|&rid| {
                    let r = CATALOG.recipe(rid);
                    r.activation_inputs.first().map(|a| {
                        let secs = (60.0 / a.per_min).round().max(1.0) as u32;
                        (a.item, secs * TICKS_PER_SEC as u32)
                    })
                });
                ctx.machine_rects.push((dev_idx, b.pos, fw, fh));
                DeviceBehavior::Machine {
                    candidate_recipes,
                    accepted_inputs,
                    activation,
                    covering_emitters: Vec::new(),
                    slot_cap,
                    input_slots: SlotLimit::Separate(slot_layout.input),
                    output_slots: SlotLimit::Separate(slot_layout.output),
                }
            }
        }
    };
    Ok(behavior)
}

/// 查询设备在指定运行模式下可自动执行的常规/发电配方列表。
///
/// 排序规则：依赖特定环境的配方优先于无环境配方，多原料配方优先于少原料配方，
/// 避免高阶配方原料齐全时被低阶子集配方抢占开机。
fn recipes_for_device(kind: BuildingId, mode: BuildingMode) -> Vec<RecipeId> {
    let mut list: Vec<RecipeId> = CATALOG
        .recipes()
        .filter(|r| {
            r.buildings.contains(&kind)
                && r.building_mode.is_none_or(|req| req == mode)
                && !r.kind.is_extraction()
                && !r.kind.is_formation()
                && !r.kind.is_environment_maintenance()
                && !r.kind.is_delivery()
        })
        .map(|r| r.id)
        .collect();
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

/// 查询气体环境发射器在指定运行模式下可执行的气体维持配方列表。
fn environment_maintenance_recipes_for_device(
    kind: BuildingId,
    mode: BuildingMode,
) -> Vec<RecipeId> {
    CATALOG
        .recipes()
        .filter(|r| {
            r.buildings.contains(&kind)
                && r.building_mode.is_none_or(|req| req == mode)
                && r.kind.is_environment_maintenance()
        })
        .map(|r| r.id)
        .collect()
}

/// 查询明晦炉在指定运行模式下可执行的阵列维持配方列表。
fn formation_maintenance_recipes_for_device(kind: BuildingId, mode: BuildingMode) -> Vec<RecipeId> {
    CATALOG
        .recipes()
        .filter(|r| {
            r.buildings.contains(&kind)
                && r.building_mode.is_none_or(|req| req == mode)
                && r.kind.is_formation_maintenance()
        })
        .map(|r| r.id)
        .collect()
}

/// 根据候选配方列表汇总允许送入设备的原料白名单位图。
fn input_whitelist(recipes: &[RecipeId]) -> [bool; ItemId::COUNT] {
    let mut mask = [false; ItemId::COUNT];
    for &rid in recipes {
        for input in CATALOG.recipe(rid).inputs {
            mask[input.item.index()] = true;
        }
    }
    mask
}

/// 设备预装物料（`initial_items`）使用的统一缓冲容量模型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InitialBufferModel {
    /// 多槽共享堆叠缓冲（协议储存箱、储液/储气罐）。
    Slotted {
        /// 单槽堆叠上限。
        slot_cap: u32,
        /// 总槽位数。
        slot_count: usize,
    },
    /// 每种物品独占一格的缓冲（常规生产机、反应池、热能池）。
    Distinct {
        /// 单格堆叠上限。
        slot_cap: u32,
        /// 槽位分配约束。
        limit: SlotLimit,
    },
    /// 激活口专用单槽缓冲（气体散布机、明晦炉）。
    Activation {
        /// 激活槽容量上限。
        cap: u32,
    },
}

/// 返回建筑在指定运行模式下预装物料对应的统一缓冲容量模型；不支持预装时返回 `None`。
pub fn initial_items_buffer_model(
    def: &BuildingDef,
    mode: BuildingMode,
) -> Option<InitialBufferModel> {
    match def.role {
        BuildingRole::Warehouse(WarehouseRole::Stash {
            slot_count,
            slot_cap,
            ..
        }) => Some(InitialBufferModel::Slotted {
            slot_cap,
            slot_count: usize::from(slot_count),
        }),
        BuildingRole::Warehouse(WarehouseRole::Tank { capacity }) => {
            Some(InitialBufferModel::Slotted {
                slot_cap: capacity,
                slot_count: 1,
            })
        }
        BuildingRole::Machine { slot_cap, .. } => {
            let layout = def.machine_slot_layout(mode)?;
            Some(InitialBufferModel::Distinct {
                slot_cap,
                limit: SlotLimit::Separate(layout.input),
            })
        }
        BuildingRole::Reactor {
            slot_cap,
            shared_slots,
            ..
        } => Some(InitialBufferModel::Distinct {
            slot_cap,
            limit: SlotLimit::Shared(usize::from(shared_slots)),
        }),
        BuildingRole::ThermalGenerator { slot_cap } => Some(InitialBufferModel::Distinct {
            slot_cap,
            limit: SlotLimit::single(),
        }),
        BuildingRole::EnvironmentEmitter | BuildingRole::FormationEmitter => {
            Some(InitialBufferModel::Activation {
                cap: ACTIVATION_BUFFER_CAP,
            })
        }
        _ => None,
    }
}

/// 校验整份 `initial_items` 预装物料的接收白名单、单槽容量与槽位数约束。
///
/// 静态校验与 `SimWorld::new` 复用同一容量模型，保证校验通过的配置不会在初始化阶段静默丢料。
pub fn validate_initial_items(
    def: &BuildingDef,
    mode: BuildingMode,
    initial_items: &BTreeMap<ItemId, u32>,
) -> Vec<String> {
    if initial_items.is_empty() {
        return Vec::new();
    }
    let Some(model) = initial_items_buffer_model(def, mode) else {
        return vec!["不支持预装启动物料（initial_items）".to_string()];
    };
    let mut errors = Vec::new();
    let mut simulated = ItemBuffer::default();
    for (&item, &count) in initial_items {
        if count == 0 {
            continue;
        }
        if let Err(reason) = check_initial_item_acceptance(def, Some(mode), item) {
            errors.push(reason);
            continue;
        }
        let ok = match model {
            InitialBufferModel::Slotted {
                slot_cap,
                slot_count,
            } => simulated.try_add_slotted(item, count, slot_cap, slot_count),
            InitialBufferModel::Distinct { slot_cap, limit } => {
                simulated.try_add(item, count, slot_cap, limit)
            }
            InitialBufferModel::Activation { cap } => {
                simulated.try_add(item, count, cap, SlotLimit::single())
            }
        };
        if !ok {
            let item_name = CATALOG.item(item).name;
            let detail = match model {
                InitialBufferModel::Slotted {
                    slot_cap,
                    slot_count,
                } => format!(
                    "预装物料「{item_name}」x{count} 超出缓冲容量（共 {slot_count} 槽，单槽上限 {slot_cap}）"
                ),
                InitialBufferModel::Distinct { slot_cap, .. } => format!(
                    "预装物料「{item_name}」x{count} 超出单槽上限（{slot_cap}）或可用槽位数"
                ),
                InitialBufferModel::Activation { cap } => {
                    format!("预装激活物料「{item_name}」x{count} 超出激活槽上限（{cap}）或单槽限制")
                }
            };
            errors.push(detail);
        }
    }
    errors
}

/// 统一校验单条 `initial_items` 预装物料是否符合该建筑及运行模式的接收契约。
///
/// 静态校验与 `SimWorld::new` 编译白名单共享本套规则，确保校验通过的预装物料不会在初始化阶段被静默丢弃。
pub fn check_initial_item_acceptance(
    def: &BuildingDef,
    mode: Option<BuildingMode>,
    item: ItemId,
) -> Result<(), String> {
    let resolved_mode = mode.unwrap_or_else(|| def.default_mode());
    let item_def = CATALOG.item(item);
    match def.role {
        BuildingRole::Warehouse(WarehouseRole::Stash { .. } | WarehouseRole::Tank { .. }) => {
            if let Some(accepted_matter) = stash_accepted_matter(def)
                && item_def.matter() != accepted_matter
            {
                let matter_label = match accepted_matter {
                    ItemMatter::Solid => "固态",
                    ItemMatter::Liquid => "液态",
                    ItemMatter::Gas => "气态",
                };
                return Err(format!(
                    "仅允许预装{matter_label}物品，不支持「{}」",
                    item_def.name
                ));
            }
            Ok(())
        }
        BuildingRole::Machine { .. } => {
            let recipes = recipes_for_device(def.id, resolved_mode);
            let accepted = input_whitelist(&recipes);
            if !accepted[item.index()] {
                return Err(format!(
                    "在当前运行模式下不接收预装原料「{}」",
                    item_def.name
                ));
            }
            Ok(())
        }
        BuildingRole::Reactor { .. } => {
            if item_def.matter.is_solid() {
                return Ok(());
            }
            let recipes = recipes_for_device(def.id, resolved_mode);
            let accepted_pipe = input_whitelist(&recipes);
            if !accepted_pipe[item.index()] {
                return Err(format!(
                    "在当前运行模式下不接收预装流体/气体「{}」",
                    item_def.name
                ));
            }
            Ok(())
        }
        BuildingRole::ThermalGenerator { .. } => {
            let recipes = recipes_for_device(def.id, resolved_mode);
            let accepted_fuels = input_whitelist(&recipes);
            if !accepted_fuels[item.index()] {
                return Err(format!("仅允许预装合法燃料，不支持「{}」", item_def.name));
            }
            Ok(())
        }
        BuildingRole::EnvironmentEmitter => {
            let recipes = environment_maintenance_recipes_for_device(def.id, resolved_mode);
            let accepted_gases = input_whitelist(&recipes);
            if !accepted_gases[item.index()] {
                return Err(format!(
                    "在当前运行模式下不接收预装环境气体「{}」",
                    item_def.name
                ));
            }
            Ok(())
        }
        BuildingRole::FormationEmitter => {
            let recipes = formation_maintenance_recipes_for_device(def.id, resolved_mode);
            let accepted_gases = input_whitelist(&recipes);
            if !accepted_gases[item.index()] {
                return Err(format!(
                    "在当前运行模式下不接收预装阵列维持气体「{}」",
                    item_def.name
                ));
            }
            Ok(())
        }
        _ => Err("不支持预装启动物料（initial_items）".to_string()),
    }
}

/// 根据端口流向、端口槽位名与建筑分口配置解析该输出口的物品过滤项。
fn resolve_port_output_filter(
    flow: PortFlow,
    slot: Option<&'static str>,
    outputs: &BTreeMap<String, ItemId>,
) -> Option<ItemId> {
    if flow != PortFlow::Output {
        return None;
    }
    outputs.get(slot?).copied()
}
