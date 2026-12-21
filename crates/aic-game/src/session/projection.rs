//! 从指定地区的 `SimWorld` 与 `SessionTelemetry` 投影轻量化 2Hz 动态帧与单台设备实时详情。

use std::collections::BTreeMap;

use aic_data::{ItemId, RegionId};
use aic_sim::formation::theoretical_layers;
use aic_sim::world::ItemBuffer;
use aic_sim::{SimWorld, TICKS_PER_SEC};

use crate::session::protocol::{
    CellItemFrame, DepartedItemFrame, DeviceRuntimeDetail, DeviceRuntimeState, DeviceStatusFrame,
    FormationFrame, FormationStateFrame, LogisticsChannelRuntimeDetail, SimFrame, SlotItemFrame,
};
use crate::session::telemetry::SessionTelemetry;

/// 构造 `SimFrame` 所需的会话级头信息。
#[derive(Debug, Clone, Copy)]
pub struct FrameHeader<'a> {
    /// 当前会话标识。
    pub session_id: &'a str,
    /// 全游戏统一会话拍号。
    pub unified_tick: u64,
    /// 静态布局版本号。
    pub layout_rev: u64,
    /// 当前是否暂停。
    pub paused: bool,
    /// 当前倍速。
    pub speed: u8,
    /// 当前观看基地 `zone`。
    pub active_zone: &'a str,
}

/// 投影当前查看地区与基地的 2Hz 动态帧（使用统一观测层去抖后的状态与粘性通道）。
pub fn project_sim_frame(
    world: &SimWorld,
    telemetry: &SessionTelemetry,
    header: FrameHeader<'_>,
    inspected_detail: Option<DeviceRuntimeDetail>,
) -> SimFrame {
    let target_base_idx = world
        .compiled()
        .bases
        .iter()
        .position(|b| b.zone == header.active_zone);

    let mut cell_items = Vec::new();
    let mut departed_items = Vec::new();
    let mut device_statuses = Vec::new();
    let mut formations = Vec::new();

    if let Some(base_idx) = target_base_idx {
        for node in &world.compiled().nodes {
            if node.base_idx != base_idx {
                continue;
            }
            for (offset, &[x, y]) in node.cell_positions.iter().enumerate() {
                let slot = world.cells()[node.cell_offset + offset];
                if let Some(item) = slot.item {
                    cell_items.push(CellItemFrame {
                        channel: node.channel,
                        x,
                        y,
                        item,
                        cooldown: slot.cooldown,
                    });
                }
            }
        }

        for dep in world.departed_items() {
            if dep.base_idx != base_idx {
                continue;
            }
            departed_items.push(DepartedItemFrame {
                channel: dep.channel,
                x: dep.x,
                y: dep.y,
                item: dep.item,
            });
        }

        for (dev_idx, dev) in world.compiled().devices.iter().enumerate() {
            if dev.base_idx != base_idx {
                continue;
            }
            device_statuses.push(DeviceStatusFrame {
                pos: dev.pos,
                kind: dev.kind,
                status: telemetry.device_status(dev_idx),
            });
        }

        for (formation_idx, formation_zone) in world.compiled().formations.iter().enumerate() {
            if formation_zone.base_idx != base_idx {
                continue;
            }
            let Some(theoretical) = theoretical_layers(formation_zone).formation_state() else {
                continue;
            };
            formations.push(FormationFrame {
                rect: formation_zone.rect,
                theoretical: formation_state_frame(theoretical),
                actual: telemetry
                    .formation_actual(formation_idx)
                    .map(formation_state_frame),
                belt_cell_count: formation_zone.belt_cells.len().min(u16::MAX as usize) as u16,
                channels: telemetry.formation_channels(world, formation_idx),
            });
        }
        formations
            .sort_by_key(|frame| (frame.rect[1], frame.rect[0], frame.rect[3], frame.rect[2]));
    }

    let mut warehouse = BTreeMap::new();
    for &item in ItemId::ALL {
        let count = world.warehouse()[item.index()];
        if count > 0 {
            warehouse.insert(item, count);
        }
    }

    SimFrame {
        session_id: header.session_id.to_string(),
        tick: header.unified_tick,
        world_secs: header.unified_tick / TICKS_PER_SEC,
        layout_rev: header.layout_rev,
        paused: header.paused,
        speed: header.speed,
        region: world.compiled().region,
        zone: header.active_zone.to_string(),
        power_generation_w: world.current_power_generation(),
        power_demand_w: world.total_power_demand(),
        power_outage: telemetry.power_outage(),
        cell_items,
        departed_items,
        device_statuses,
        formations,
        warehouse,
        warehouse_cap: world.warehouse_cap(),
        inspected: inspected_detail,
    }
}

/// 按 `(region, zone, pos)` 查找并投影单台状态设备的完整实时内部详情。
pub fn project_device_detail(
    world: &SimWorld,
    telemetry: &SessionTelemetry,
    region: RegionId,
    zone: &str,
    pos: [u16; 2],
) -> Option<DeviceRuntimeDetail> {
    let base_idx = world.compiled().bases.iter().position(|b| b.zone == zone)?;
    let (dev_idx, dev) = world
        .compiled()
        .devices
        .iter()
        .enumerate()
        .find(|(_, d)| d.base_idx == base_idx && d.pos == pos)?;
    let st = &world.device_states()[dev_idx];
    let inputs = match &dev.behavior {
        aic_sim::compiler::DeviceBehavior::RebuildingSupplyPort { .. } => world
            .rebuilding_supply()
            .iter()
            .map(|(&item, &count)| SlotItemFrame {
                item,
                count: u32::try_from(count).unwrap_or(u32::MAX),
            })
            .collect(),
        _ => project_buffer(&st.inputs),
    };

    Some(DeviceRuntimeDetail {
        region,
        zone: zone.to_string(),
        pos: dev.pos,
        kind: dev.kind,
        state: DeviceRuntimeState::Device {
            status: telemetry.device_status(dev_idx),
            activated: telemetry.device_activated(dev_idx),
            inputs,
            outputs: project_buffer(&st.outputs),
            channels: telemetry.device_channels(world, dev_idx),
            environments: telemetry.device_environments(dev_idx),
            activation_speed_per_min: telemetry.device_activation_speed_per_min(dev_idx),
        },
    })
}

/// 按 `(region, zone, pos)` 查找并投影 1×1 物流功能件的完整实时通道详情。
///
/// 桥接器在同一坐标对应南北、东西两个独立节点，均按编译顺序返回。
pub fn project_logistics_detail(
    world: &SimWorld,
    region: RegionId,
    zone: &str,
    pos: [u16; 2],
) -> Option<DeviceRuntimeDetail> {
    let base_idx = world.compiled().bases.iter().position(|b| b.zone == zone)?;
    let mut building_kind = None;
    let mut channel_kind = None;
    let mut channels = Vec::new();
    for (node_idx, node) in world.compiled().nodes.iter().enumerate() {
        if node.base_idx != base_idx
            || node.kind.is_segment()
            || node.start_pos != pos
            || node.end_pos != pos
        {
            continue;
        }
        let Some(kind) = node.building_kind else {
            continue;
        };
        if building_kind.is_some_and(|existing| existing != kind) {
            continue;
        }
        building_kind = Some(kind);
        channel_kind = Some(node.channel);
        let slot = world.cells()[node.cell_offset];
        let state = world.node_state(node_idx);
        channels.push(LogisticsChannelRuntimeDetail {
            kind: node.kind,
            item: slot.item,
            total_passed: node.total_limit.map(|_| state.total_passed),
        });
    }
    Some(DeviceRuntimeDetail {
        region,
        zone: zone.to_string(),
        pos,
        kind: building_kind?,
        state: DeviceRuntimeState::Logistics {
            channel: channel_kind?,
            channels,
        },
    })
}

/// 按 `(region, zone, pos)` 统一投影状态设备或 1×1 物流功能件的实时详情。
pub fn project_inspected_detail(
    world: &SimWorld,
    telemetry: &SessionTelemetry,
    region: RegionId,
    zone: &str,
    pos: [u16; 2],
) -> Option<DeviceRuntimeDetail> {
    if let Some(detail) = project_device_detail(world, telemetry, region, zone, pos) {
        return Some(detail);
    }
    project_logistics_detail(world, region, zone, pos)
}

/// 将阵列类型与阶数转换为协议帧。
fn formation_state_frame(state: aic_sim::formation::FormationState) -> FormationStateFrame {
    FormationStateFrame {
        kind: state.kind,
        layers: state.layers.min(u8::MAX as usize) as u8,
    }
}

/// 将紧凑物品缓冲投影为有序前端槽位列表。
fn project_buffer(buffer: &ItemBuffer) -> Vec<SlotItemFrame> {
    let mut slots: Vec<SlotItemFrame> = buffer
        .slots
        .iter()
        .map(|&(item, count)| SlotItemFrame { item, count })
        .collect();
    slots.sort_by_key(|s| s.item.index());
    slots
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use aic_data::{BuildingId, CATALOG, Direction, ItemId, RegionId};
    use aic_sim::compiler::LogisticsNodeKind;
    use aic_sim::factory::{BaseFactory, BuildingPlacement, PathSegment};
    use aic_sim::{SimOptions, SimWorld, compile_region};

    use super::*;
    use crate::session::telemetry::SessionTelemetry;

    fn place(kind: BuildingId, pos: [u16; 2]) -> BuildingPlacement {
        BuildingPlacement {
            kind,
            pos,
            rot: 0,
            mode: None,
            item: None,
            rate: None,
            limit: None,
            disabled: false,
            storage_mode: false,
            initial_items: BTreeMap::new(),
            formations: Vec::new(),
            auto_clear: false,
            outputs: BTreeMap::new(),
            source: None,
            sink: false,
        }
    }

    fn test_options() -> SimOptions {
        SimOptions {
            power_mode: aic_sim::PowerMode::Infinite,
            stop_on_blackout: false,
            ..SimOptions::default()
        }
    }

    /// 8 类 1×1 物流功能件都应返回物流节点详情，桥接器同时给出南北、东西两条独立通道。
    #[test]
    fn all_eight_logistics_fittings_project_node_runtime_details() {
        let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();
        let cases = [
            (
                BuildingId::BeltSplitter,
                [2, 2],
                LogisticsNodeKind::Splitter,
                1,
            ),
            (
                BuildingId::BeltConverger,
                [5, 2],
                LogisticsNodeKind::Converger,
                1,
            ),
            (
                BuildingId::BeltConnector,
                [8, 2],
                LogisticsNodeKind::ConnectorNs,
                2,
            ),
            (
                BuildingId::BeltAdmission,
                [11, 2],
                LogisticsNodeKind::Admission,
                1,
            ),
            (
                BuildingId::PipeSplitter,
                [2, 6],
                LogisticsNodeKind::Splitter,
                1,
            ),
            (
                BuildingId::PipeConverger,
                [5, 6],
                LogisticsNodeKind::Converger,
                1,
            ),
            (
                BuildingId::PipeConnector,
                [8, 6],
                LogisticsNodeKind::ConnectorNs,
                2,
            ),
            (
                BuildingId::PipeAdmission,
                [11, 6],
                LogisticsNodeKind::Admission,
                1,
            ),
        ];
        let factory = BaseFactory {
            buildings: cases
                .iter()
                .map(|&(kind, pos, ..)| place(kind, pos))
                .collect(),
            ..BaseFactory::default()
        };
        let compiled =
            compile_region(RegionId::Wuling, &[(base, &factory)]).expect("8 类物流功能件应可编译");
        let world = SimWorld::new(Arc::new(compiled), test_options());
        let telemetry = SessionTelemetry::new(&world);

        for &(kind, pos, first_node_kind, expected_channels) in &cases {
            let logistics = project_logistics_detail(&world, RegionId::Wuling, "yinglongguan", pos)
                .unwrap_or_else(|| panic!("{kind:?} 应返回物流功能件详情"));
            assert_eq!(logistics.kind, kind);
            assert_eq!(logistics.pos, pos);
            let wire = serde_json::to_value(&logistics).expect("详情应可序列化为协议 JSON");
            assert_eq!(wire["detail_kind"], "logistics");
            assert_eq!(wire["kind"], serde_json::to_value(kind).unwrap());
            let channel_wire = &wire["channels"][0];
            assert!(
                channel_wire.get("cooldown").is_none(),
                "功能件通道不下发冷却拍数"
            );
            assert!(
                channel_wire.get("passed_total").is_none(),
                "功能件通道不下发本次累计放行"
            );
            assert!(
                channel_wire.get("window_quota").is_none(),
                "功能件通道不下发限流窗口配额"
            );
            let DeviceRuntimeState::Logistics {
                channel: _,
                channels,
            } = &logistics.state
            else {
                panic!("{kind:?} 应使用 DeviceRuntimeDetail 的物流通道态");
            };
            assert_eq!(channels.len(), expected_channels, "{kind:?}");
            assert_eq!(channels[0].kind, first_node_kind, "{kind:?}");
            if expected_channels == 2 {
                assert_eq!(
                    channels[1].kind,
                    LogisticsNodeKind::ConnectorEw,
                    "桥接器第二通道应为东西向"
                );
            }
            for channel in channels {
                assert_eq!(channel.item, None, "{kind:?} 初始应无在途物品");
            }

            let unified =
                project_inspected_detail(&world, &telemetry, RegionId::Wuling, "yinglongguan", pos)
                    .expect("统一检视入口应找到物流功能件");
            assert!(
                matches!(unified.state, DeviceRuntimeState::Logistics { .. }),
                "{kind:?} 应投影为 DeviceRuntimeDetail 的物流通道态"
            );
        }
    }

    /// 分流器详情只报告当前格内物品；限流/定量准入口额外报告各自的持久化计数。
    #[test]
    fn fitting_details_report_current_item_and_admission_counters() {
        let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
        let mut unloader = place(BuildingId::WarehouseUnloader, [1, 5]);
        unloader.item = Some(ItemId::OriginiumOre);
        let loader = place(BuildingId::WarehouseLoader, [1, 8]);
        let mut admission = place(BuildingId::BeltAdmission, [12, 2]);
        admission.item = Some(ItemId::OriginiumOre);
        admission.rate = Some(12);
        let mut limited = place(BuildingId::BeltAdmission, [15, 2]);
        limited.item = Some(ItemId::OriginiumOre);
        limited.limit = Some(3);
        let factory = BaseFactory {
            buildings: vec![
                unloader,
                place(BuildingId::BeltSplitter, [2, 6]),
                loader,
                admission,
                limited,
                place(BuildingId::WarehouseBusSource, [1, 1]),
                place(BuildingId::WarehouseBusSource, [1, 9]),
            ],
            belts: vec![PathSegment {
                dir_in: Direction::North,
                dir_out: Direction::South,
                pts: vec![[2, 7]],
            }],
            initial_warehouse: BTreeMap::from([(ItemId::OriginiumOre, 100)]),
            ..BaseFactory::default()
        };
        let compiled = compile_region(RegionId::Wuling, &[(base, &factory)])
            .expect("带分流器与限流准入口的基地应可编译");
        let mut world = SimWorld::new(Arc::new(compiled), test_options());
        let mut telemetry = SessionTelemetry::new(&world);

        let mut saw_item = false;
        for _ in 0..40 {
            assert!(world.step());
            telemetry.observe(&world);
            let detail =
                project_logistics_detail(&world, RegionId::Wuling, "city", [2, 6]).unwrap();
            let DeviceRuntimeState::Logistics { channels, .. } = &detail.state else {
                panic!("分流器应投影为 DeviceRuntimeDetail 的物流通道态");
            };
            let channel = &channels[0];
            if channel.item == Some(ItemId::OriginiumOre) {
                saw_item = true;
            }
        }
        assert!(saw_item, "分流器应被观测到持有在途物品");

        // 第 1 拍已刷新限流窗口：12/min = 2 件 / 10 秒窗口。
        let telemetry = SessionTelemetry::new(&world);
        let rate_detail =
            project_inspected_detail(&world, &telemetry, RegionId::Wuling, "city", [12, 2])
                .expect("限流准入口应返回详情");
        let DeviceRuntimeState::Logistics { channels, .. } = rate_detail.state else {
            panic!("准入口应投影为 DeviceRuntimeDetail 的物流通道态");
        };
        assert_eq!(channels[0].total_passed, None);

        let limited_detail =
            project_logistics_detail(&world, RegionId::Wuling, "city", [15, 2]).unwrap();
        let DeviceRuntimeState::Logistics { channels, .. } = limited_detail.state else {
            panic!("定量准入口应投影为 DeviceRuntimeDetail 的物流通道态");
        };
        assert_eq!(channels[0].total_passed, Some(0));
    }
}
