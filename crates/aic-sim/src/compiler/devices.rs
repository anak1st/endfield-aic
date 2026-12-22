//! 常规建筑与状态设备的编译期实例化、行为原型映射与配方白名单构建。

use std::collections::BTreeMap;

use aic_data::{
    BuildingDef, BuildingMode, BuildingRole, CATALOG, ConduitFlow, FormationPolarity, ItemId,
    ItemMatter, PortFlow, PortKind, REBUILDING_SUPPLY_CYCLE_SECS, REBUILDING_SUPPLY_ITEM_CAPACITY,
    REBUILDING_SUPPLY_QUOTAS, RangeEffect, WarehouseRole,
};

use crate::SimError;
use crate::compiler::schema::{CompiledDevice, CompiledPort, DeviceBehavior, Endpoint};
use crate::compiler::wiring::BaseWireContext;
use crate::factory::device_rules::{
    environment_maintenance_recipes_for_device, formation_maintenance_recipes_for_device,
    input_whitelist, recipes_for_device, stash_accepted_matter,
};
use crate::factory::{
    BuildingPlacement, WorldRect, range_matches_footprint, range_world_rect, rotate_footprint,
    rotate_point,
};
use crate::primitives::{SlotLimit, TICKS_PER_SEC};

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
        }) => DeviceBehavior::LocalStorage {
            accepted_matter: stash_accepted_matter(def).unwrap_or(ItemMatter::Solid),
            can_upload: in_power_range && !b.disabled && !b.storage_mode,
            slot_count: usize::from(slot_count),
            slot_cap,
            upload_interval_ticks: u64::from(upload_interval_secs) * TICKS_PER_SEC,
        },
        BuildingRole::Warehouse(WarehouseRole::Tank { capacity }) => {
            let accepted_matter = stash_accepted_matter(def).unwrap_or(ItemMatter::Solid);
            DeviceBehavior::LocalStorage {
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
