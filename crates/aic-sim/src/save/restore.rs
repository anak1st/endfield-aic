//! 存档运行态快照的鲁棒恢复（世界全局、配额、重建供应与物流节点恢复）。
//!
//! 恢复过程采用「按语义坐标锚点对齐 + 逐项合法性清洗」策略：
//! - 拓扑与数据完好时，可逐 tick 精确恢复运行态；
//! - 若存档文件经过手工编辑或蓝图增删，自动裁剪溢出数值、剔除非法物理形态物品与不兼容配方通道，
//!   并将全部修复动作记录为可读中文告警，而不是因单点不一致使整份存档不可用。

use std::collections::{HashMap, VecDeque};

use aic_data::{CATALOG, PortKind, REBUILDING_SUPPLY_ITEM_CAPACITY, REBUILDING_SUPPLY_QUOTAS};

use crate::compiler::{CompiledNode, LogisticsNodeKind, port_period_ticks};
pub use crate::save::capture::capture_world_snapshot;
use crate::save::restore_device::restore_devices;
use crate::save::schema::{NodeSnapshot, WorldSnapshot};
use crate::world::{CellSlot, NodeState, PowerMode, SimWorld};

/// 将外部存档中的 `WorldSnapshot` 鲁棒恢复到已编译的 `SimWorld` 中。
///
/// 恢复步骤：
/// 1. 恢复世界时钟与电网断电状态（无限电力模式自动清除断电标记）；
/// 2. 按物品标识恢复地区有限资源配额池，自动归并异常 `1/6` 余数并忽略非限额物品；
/// 3. 恢复全区共享的重建供应端口任务物品缓存；
/// 4. 按 `(zone, kind, pos)` 语义锚点恢复各设备缓存、配方通道、激活态与端口冷却，并逐项校验白名单与槽位容量；
/// 5. 按 `(zone, channel, kind, start_pos, end_pos, cell_len)` 恢复各物流节点状态与在途格槽，剔除跨形态物品与溢出冷却。
pub fn restore_world_snapshot(world: &mut SimWorld, snap: &WorldSnapshot) {
    // 1. 世界时钟、随机状态与电网状态
    world.tick = snap.tick;
    world.rng_state = snap.rng_state;
    if world.options.power_mode == PowerMode::Infinite {
        world.power_outage = false;
        world.consecutive_blackout_ticks = 0;
    } else {
        world.power_outage = snap.power_outage;
        world.consecutive_blackout_ticks = snap.consecutive_blackout_ticks;
    }

    // 2. 有限自然资源配额池
    for (&item, &qs) in &snap.quotas {
        let q = &mut world.quotas[item.index()];
        if !q.is_limited {
            world.restore_warnings.push(format!(
                "存档恢复：物品「{}」在当前地区不受资源配额限制，已忽略其配额快照",
                CATALOG.item(item).name
            ));
            continue;
        }
        let mut avail = qs.available;
        let mut rem = qs.sixth_remainder;
        if rem >= 6 {
            let carry = rem / 6;
            rem %= 6;
            avail = avail.saturating_add(carry);
            world.restore_warnings.push(format!(
                "存档恢复：资源「{}」的 1/6 余数 {} 超出范围，已归并 {carry} 件至可用配额",
                CATALOG.item(item).name,
                qs.sixth_remainder
            ));
        }
        q.sixth_remainder = rem;
        q.available = avail;
    }

    // 3. 恢复重建供应共享仓库（仅保留合法任务物品并按单品种容量上限钳位）
    world.rebuilding_supply.clear();
    let max_cap = u64::from(REBUILDING_SUPPLY_ITEM_CAPACITY);
    for (&item, &count) in &snap.rebuilding_supply {
        if count == 0 {
            continue;
        }
        let is_quota_item = REBUILDING_SUPPLY_QUOTAS.iter().any(|q| q.item == item);
        if !is_quota_item {
            world.restore_warnings.push(format!(
                "存档恢复：重建供应缓存中的物品「{}」不是重建任务物品，已忽略",
                CATALOG.item(item).name
            ));
            continue;
        }
        let clamped = count.min(max_cap);
        if clamped < count {
            world.restore_warnings.push(format!(
                "存档恢复：重建供应缓存中的「{}」数量 {} 超出上限 {}，已截断",
                CATALOG.item(item).name,
                count,
                max_cap
            ));
        }
        world.rebuilding_supply.insert(item, clamped);
    }

    // 4. 设备物理运行态按语义锚点匹配与清洗恢复
    restore_devices(world, &snap.devices);

    // 5. 物流节点与稀疏在途格槽按语义锚点匹配与清洗恢复
    restore_nodes(world, &snap.nodes);
}

/// 按语义坐标锚点恢复物流节点控制态与稀疏在途格槽，并校验通道物理形态与冷却上限。
fn restore_nodes(world: &mut SimWorld, snapshots: &[NodeSnapshot]) {
    type NodeAnchor<'a> = (
        &'a str,
        PortKind,
        LogisticsNodeKind,
        [u16; 2],
        [u16; 2],
        usize,
    );
    let mut index_by_anchor: HashMap<NodeAnchor<'_>, VecDeque<usize>> = HashMap::new();
    for (nid, node) in world.compiled.nodes.iter().enumerate() {
        let zone = world.compiled.bases[node.base_idx].zone.as_str();
        index_by_anchor
            .entry((
                zone,
                node.channel,
                node.kind,
                node.start_pos,
                node.end_pos,
                node.cell_len,
            ))
            .or_default()
            .push_back(nid);
    }

    // 物流运行态以快照为准：清空全部格槽与控制态后再按锚点回填，
    // 避免零状态节点或旧运行态残留绕过清洗。
    for cell in &mut world.cells {
        *cell = CellSlot::default();
    }
    for state in &mut world.nodes {
        *state = NodeState::default();
    }

    let mut unmatched = 0usize;
    for ns in snapshots {
        let key = (
            ns.zone.as_str(),
            ns.channel,
            ns.kind,
            ns.start_pos,
            ns.end_pos,
            ns.cell_len,
        );
        let Some(nid) = index_by_anchor.get_mut(&key).and_then(VecDeque::pop_front) else {
            unmatched += 1;
            continue;
        };
        let node = &world.compiled.nodes[nid];
        let state = &mut world.nodes[nid];
        state.out_cursor = if node.outputs.is_empty() {
            0
        } else {
            ns.out_cursor % node.outputs.len()
        };
        state.in_cursor = if node.inputs.is_empty() {
            0
        } else {
            ns.in_cursor % node.inputs.len()
        };
        restore_node_control(node, ns, state, &mut world.restore_warnings);

        let max_cd = port_period_ticks(node.channel);
        let port_kind = node.channel;
        let mut seen_offsets = vec![false; node.cell_len];
        for &cell in &ns.cells {
            if cell.offset >= node.cell_len {
                world.restore_warnings.push(format!(
                    "存档恢复：基地 {} 物流节点({},{}) 格槽偏移 {} 越界（长度 {}），已忽略",
                    ns.zone, node.start_pos[0], node.start_pos[1], cell.offset, node.cell_len
                ));
                continue;
            }
            if std::mem::replace(&mut seen_offsets[cell.offset], true) {
                world.restore_warnings.push(format!(
                    "存档恢复：基地 {} 物流节点({},{}) 的格槽偏移 {} 重复，已忽略后出现的条目",
                    ns.zone, node.start_pos[0], node.start_pos[1], cell.offset
                ));
                continue;
            }
            if !port_kind.accepts(CATALOG.item(cell.item).matter()) {
                world.restore_warnings.push(format!(
                    "存档恢复：基地 {} 物流节点({},{}) 包含与通道形态不匹配的物品「{}」，已清理",
                    ns.zone,
                    node.start_pos[0],
                    node.start_pos[1],
                    CATALOG.item(cell.item).name
                ));
                continue;
            }
            let cooldown = if cell.cooldown > max_cd {
                world.restore_warnings.push(format!(
                    "存档恢复：基地 {} 物流节点({},{}) 格槽冷却 {} 超出通道上限 {max_cd}，已裁剪",
                    ns.zone, node.start_pos[0], node.start_pos[1], cell.cooldown
                ));
                max_cd
            } else {
                cell.cooldown
            };
            world.cells[node.cell_offset + cell.offset] = CellSlot {
                item: Some(cell.item),
                cooldown,
            };
        }
    }

    if unmatched > 0 {
        world.restore_warnings.push(format!(
            "存档恢复：{unmatched} 个物流节点的旧在途状态因布局变动未匹配到对应路径，已安全忽略"
        ));
    }
}

/// 按节点类型、限流速率与定量上限校验并恢复控制计数，忽略不适用于该节点的脏字段。
fn restore_node_control(
    node: &CompiledNode,
    ns: &NodeSnapshot,
    state: &mut NodeState,
    warnings: &mut Vec<String>,
) {
    let label = format!(
        "基地 {} 物流节点({},{})",
        ns.zone, node.start_pos[0], node.start_pos[1]
    );
    let admission = node.kind == LogisticsNodeKind::Admission;

    if let Some(rate) = node.rate_limit_per_min.filter(|_| admission) {
        let max_quota = rate.div_ceil(6);
        if ns.window_quota > max_quota {
            warnings.push(format!(
                "存档恢复：{label} 准入口窗口配额 {} 超过当前速率上限 {max_quota}，已裁剪",
                ns.window_quota
            ));
        }
        state.window_quota = ns.window_quota.min(max_quota);
        if ns.window_rem >= 6 {
            warnings.push(format!(
                "存档恢复：{label} 准入口 1/6 余数 {} 超出范围，已规范到 0..6",
                ns.window_rem
            ));
        }
        state.window_rem = ns.window_rem % 6;
    } else if ns.window_quota != 0 || ns.window_rem != 0 {
        warnings.push(format!(
            "存档恢复：{label} 未配置有效限流却带有窗口配额/余数，已清零"
        ));
    }

    if let Some(limit) = node.total_limit.filter(|_| admission) {
        if ns.total_passed > limit {
            warnings.push(format!(
                "存档恢复：{label} 累计通行 {} 超过定量上限 {limit}，已裁剪",
                ns.total_passed
            ));
        }
        state.total_passed = ns.total_passed.min(limit);
    } else if ns.total_passed != 0 {
        warnings.push(format!(
            "存档恢复：{label} 未配置定量上限却带有累计通行量，已清零"
        ));
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::factory::{BaseFactory, BuildingPlacement, PathSegment};
    use crate::save::RegionSave;
    use crate::save::restore_device::restore_channels;
    use crate::save::schema::{
        ActiveChannelSnapshot, CellSnapshot, DeviceSnapshot, QuotaSnapshot, SlotSnapshot,
    };
    use crate::world::{PowerMode, SimOptions};
    use aic_data::{BuildingId, Direction, ItemId, RecipeId, RegionId};

    fn make_placement(kind: BuildingId, pos: [u16; 2]) -> BuildingPlacement {
        BuildingPlacement::new(kind, pos)
    }

    /// 反应池恢复不设固定通道上限，显式声明通道上限的设备仍须按上限裁剪。
    #[test]
    fn restore_channels_respects_optional_channel_limit() {
        let candidates = [
            RecipeId::MixLiquidXiranite,
            RecipeId::MixJincaoSolution,
            RecipeId::MixYazhenSolution,
            RecipeId::MixXirconEffluent,
            RecipeId::MixXircon,
        ];
        let source: Vec<ActiveChannelSnapshot> = candidates
            .iter()
            .map(|&recipe| ActiveChannelSnapshot {
                recipe,
                remaining_ticks: 4,
                outcome_index: None,
            })
            .collect();

        let mut restored = Vec::new();
        let mut warnings = Vec::new();
        restore_channels(
            &mut restored,
            &source,
            &candidates,
            None,
            "反应池",
            &mut warnings,
        );
        assert_eq!(
            restored.len(),
            candidates.len(),
            "未设上限的反应池应保留全部合法通道"
        );
        assert!(
            warnings.is_empty(),
            "合法通道恢复不应产生告警：{warnings:?}"
        );

        let mut limited = Vec::new();
        let mut limited_warnings = Vec::new();
        restore_channels(
            &mut limited,
            &source,
            &candidates,
            Some(1),
            "单通道设备",
            &mut limited_warnings,
        );
        assert_eq!(limited.len(), 1, "显式通道上限仍应限制恢复数量");
        assert!(
            limited_warnings
                .iter()
                .any(|warning| warning.contains("配方通道数超出上限 1")),
            "裁剪超限通道时应给出中文告警：{limited_warnings:?}"
        );
    }

    /// 全区共享的重建仓库应以当前格式原样往返。
    #[test]
    fn shared_rebuilding_store_roundtrips_through_snapshot() {
        let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
        let factory = BaseFactory {
            buildings: vec![make_placement(BuildingId::RebuildingSupplyPort, [4, 2])],
            ..BaseFactory::default()
        };
        let mut save = RegionSave::from_bases(RegionId::Wuling, &[(base, &factory)]);
        let allowed = ItemId::CupkgLuminariteComponent;
        let cube = ItemId::CupriumBrightCube;
        save.runtime = Some(WorldSnapshot {
            tick: 7,
            rebuilding_supply: BTreeMap::from([(allowed, 5), (cube, 8000)]),
            ..WorldSnapshot::default()
        });

        let world = save
            .into_world(SimOptions {
                power_mode: PowerMode::Infinite,
                ..SimOptions::default()
            })
            .expect("带共享重建缓存的存档应能恢复");
        assert_eq!(world.rebuilding_supply().get(&allowed), Some(&5));
        assert_eq!(world.rebuilding_supply().get(&cube), Some(&8000));

        let roundtrip = world.capture_save(BTreeMap::from([("city".to_string(), factory)]));
        let snapshot = roundtrip.runtime.expect("运行态应随存档保存");
        assert_eq!(
            snapshot.rebuilding_supply,
            BTreeMap::from([(allowed, 5), (cube, 8000)]),
            "共享重建缓存应完整写入下一份快照"
        );
    }

    /// 被手工篡改的重建供应缓存应剔除非任务物品并截断超上限数量，同时输出恢复告警。
    #[test]
    fn dirty_rebuilding_supply_is_sanitized_with_warnings() {
        let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
        let factory = BaseFactory {
            buildings: vec![make_placement(BuildingId::RebuildingSupplyPort, [4, 2])],
            ..BaseFactory::default()
        };
        let mut save = RegionSave::from_bases(RegionId::Wuling, &[(base, &factory)]);
        let cap = u64::from(REBUILDING_SUPPLY_ITEM_CAPACITY);
        save.runtime = Some(WorldSnapshot {
            tick: 10,
            rebuilding_supply: BTreeMap::from([
                (ItemId::CupkgLuminariteComponent, cap + 500),
                (ItemId::OriginiumOre, 42),
                (ItemId::CupriumBrightCube, 0),
            ]),
            ..WorldSnapshot::default()
        });

        let world = save
            .into_world(SimOptions {
                power_mode: PowerMode::Infinite,
                ..SimOptions::default()
            })
            .expect("脏重建供应快照应能清洗恢复");
        assert_eq!(
            world.rebuilding_supply(),
            &BTreeMap::from([(ItemId::CupkgLuminariteComponent, cap)]),
            "应仅保留合法任务物品并钳位到上限"
        );
        assert!(
            world
                .restore_warnings()
                .iter()
                .any(|w| w.contains("不是重建任务物品")),
            "剔除非任务物品时应给出告警：{:?}",
            world.restore_warnings()
        );
        assert!(
            world
                .restore_warnings()
                .iter()
                .any(|w| w.contains("超出上限")),
            "超上限截断时应给出告警：{:?}",
            world.restore_warnings()
        );
    }

    /// 校验被手工篡改或布局变动后的脏存档能够鲁棒恢复：
    /// 裁剪溢出库存、清理跨形态非法物品与非法配方通道、保留其余合法运行态并产出清晰中文告警。
    #[test]
    fn dirty_edited_save_recovers_robustly_with_diagnostics() {
        let base = CATALOG.base(RegionId::ValleyIv, "pass").unwrap();
        let factory = BaseFactory {
            buildings: vec![
                make_placement(BuildingId::RelayTower, [0, 0]),
                make_placement(BuildingId::RefiningUnit, [4, 2]),
            ],
            belts: vec![PathSegment {
                dir_in: Direction::West,
                dir_out: Direction::East,
                pts: vec![[7, 3], [9, 3]],
            }],
            ..BaseFactory::default()
        };

        let mut save = RegionSave::from_bases(RegionId::ValleyIv, &[(base, &factory)]);
        // 1. 注入严重超出地区仓库上限的总仓库存
        save.warehouse.insert(ItemId::OriginiumOre, 999_999_999);
        // 2. 注入被篡改的运行态快照（含非法物品、溢出堆叠、非法配方、超上限冷却、已删设备残留）
        save.runtime = Some(WorldSnapshot {
            tick: 100,
            power_outage: false,
            consecutive_blackout_ticks: 0,
            rng_state: 0,
            rebuilding_supply: BTreeMap::new(),
            quotas: BTreeMap::from([(
                ItemId::OriginiumOre,
                QuotaSnapshot {
                    sixth_remainder: 19,
                    available: 5,
                },
            )]),
            devices: vec![
                DeviceSnapshot {
                    zone: "pass".to_string(),
                    kind: BuildingId::RefiningUnit,
                    pos: [4, 2],
                    inputs: vec![
                        // 非法液态物品（常规精炼炉固态模式不应接收清水）
                        SlotSnapshot {
                            item: ItemId::WaterClean,
                            count: 10,
                        },
                        // 合法矿石但数量严重溢出单槽堆叠上限 50
                        SlotSnapshot {
                            item: ItemId::OriginiumOre,
                            count: 500,
                        },
                    ],
                    outputs: Vec::new(),
                    activation: Vec::new(),
                    activation_energy: 20,
                    active_environment: None,
                    channels: vec![ActiveChannelSnapshot {
                        // 水泵抽水配方不属于精炼炉，应被清理
                        recipe: RecipeId::PumpCleanWater,
                        remaining_ticks: 10,
                        outcome_index: None,
                    }],
                    recent_recipes: Vec::new(),
                    out_cursor: 99,
                    port_cooldowns: vec![99],
                },
                // 已从基地删除的幽灵设备快照
                DeviceSnapshot {
                    zone: "pass".to_string(),
                    kind: BuildingId::ShreddingUnit,
                    pos: [25, 25],
                    inputs: Vec::new(),
                    outputs: Vec::new(),
                    activation: Vec::new(),
                    activation_energy: 0,
                    active_environment: None,
                    channels: Vec::new(),
                    recent_recipes: Vec::new(),
                    out_cursor: 0,
                    port_cooldowns: Vec::new(),
                },
            ],
            nodes: vec![NodeSnapshot {
                zone: "pass".to_string(),
                channel: PortKind::Belt,
                kind: LogisticsNodeKind::BeltSegment,
                start_pos: [7, 3],
                end_pos: [9, 3],
                cell_len: 3,
                out_cursor: 0,
                in_cursor: 0,
                window_quota: 0,
                window_rem: 0,
                total_passed: 0,
                cells: vec![
                    // 非法：液态塞上传送带
                    CellSnapshot {
                        offset: 0,
                        item: ItemId::WaterClean,
                        cooldown: 1,
                    },
                    // 合法物品但冷却值溢出（传送带周期上限为 4）
                    CellSnapshot {
                        offset: 1,
                        item: ItemId::Origocrust,
                        cooldown: 99,
                    },
                    // 越界偏移
                    CellSnapshot {
                        offset: 8,
                        item: ItemId::Origocrust,
                        cooldown: 1,
                    },
                ],
            }],
        });

        let (report, next_save) = save
            .simulate(SimOptions {
                duration_secs: 20,
                warmup_secs: 0,
                power_mode: PowerMode::Infinite,
                ..SimOptions::default()
            })
            .expect("脏存档应通过鲁棒恢复顺利推进而不崩溃");

        let cap = CATALOG.region(RegionId::ValleyIv).warehouse_cap_per_item as u64;
        assert!(
            *next_save.warehouse.get(&ItemId::OriginiumOre).unwrap_or(&0) <= cap,
            "总仓溢出库存应已被安全裁剪至上限 {cap}"
        );
        assert!(
            report.warnings.iter().any(|w| w.contains("超出地区上限")),
            "应产出总仓溢出裁剪告警：{:?}",
            report.warnings
        );
        assert!(
            report.warnings.iter().any(|w| w.contains("不合法物品")),
            "应产出设备非法物品清理告警：{:?}",
            report.warnings
        );
        assert!(
            report.warnings.iter().any(|w| w.contains("超出堆叠上限")),
            "应产出设备堆叠溢出裁剪告警：{:?}",
            report.warnings
        );
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.contains("不再受当前设备模式支持")),
            "应产出非法配方通道清理告警：{:?}",
            report.warnings
        );
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.contains("与通道形态不匹配")),
            "应产出传送带非法液态物品清理告警：{:?}",
            report.warnings
        );
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.contains("未匹配到对应位置")),
            "应产出已删设备快照忽略告警：{:?}",
            report.warnings
        );
        // 合法的源矿在裁剪至 50 后仍应正常由精炼炉烧制出晶体外壳
        assert!(
            report
                .item_stat(ItemId::Origocrust)
                .is_some_and(|s| s.produced_per_min > 0.0),
            "合法缓存经裁剪恢复后应继续正常生产"
        );
    }

    /// 准入口窗口配额、余数与累计通行量必须按当前节点配置夹取，不适用节点不得残留脏计数。
    #[test]
    fn restore_node_control_clamps_admission_counters_and_clears_irrelevant_fields() {
        let admission = CompiledNode {
            base_idx: 0,
            channel: PortKind::Belt,
            kind: LogisticsNodeKind::Admission,
            building_kind: Some(BuildingId::BeltAdmission),
            start_pos: [2, 2],
            end_pos: [2, 2],
            cell_offset: 0,
            cell_len: 1,
            cell_positions: vec![[2, 2]],
            placement_order: 0,
            item_filter: None,
            rate_limit_per_min: Some(12),
            total_limit: Some(3),
            external_source: None,
            inputs: Vec::new(),
            outputs: Vec::new(),
        };
        let snapshot = NodeSnapshot {
            zone: "city".to_string(),
            channel: PortKind::Belt,
            kind: LogisticsNodeKind::Admission,
            start_pos: [2, 2],
            end_pos: [2, 2],
            cell_len: 1,
            out_cursor: 0,
            in_cursor: 0,
            window_quota: 999,
            window_rem: 17,
            total_passed: 999,
            cells: Vec::new(),
        };
        let mut state = NodeState::default();
        let mut warnings = Vec::new();
        restore_node_control(&admission, &snapshot, &mut state, &mut warnings);
        assert_eq!(state.window_quota, 2, "12/min 每 10 秒窗口最多发放 2 件");
        assert_eq!(state.window_rem, 5, "1/6 余数应规范到 0..6");
        assert_eq!(state.total_passed, 3, "累计通行量不得超过当前定量上限");
        assert_eq!(
            warnings.len(),
            3,
            "三项被裁剪字段都应有中文告警：{warnings:?}"
        );

        let mut valid = NodeState::default();
        let mut valid_snapshot = snapshot.clone();
        valid_snapshot.window_quota = 2;
        valid_snapshot.window_rem = 4;
        valid_snapshot.total_passed = 2;
        let mut valid_warnings = Vec::new();
        restore_node_control(&admission, &valid_snapshot, &mut valid, &mut valid_warnings);
        assert_eq!(valid.window_quota, 2);
        assert_eq!(valid.window_rem, 4);
        assert_eq!(valid.total_passed, 2);
        assert!(
            valid_warnings.is_empty(),
            "合法计数恢复不应改值或告警：{valid_warnings:?}"
        );

        let splitter = CompiledNode {
            kind: LogisticsNodeKind::Splitter,
            building_kind: Some(BuildingId::BeltSplitter),
            rate_limit_per_min: None,
            total_limit: None,
            ..admission.clone()
        };
        let dirty_splitter = NodeSnapshot {
            kind: LogisticsNodeKind::Splitter,
            window_quota: 7,
            window_rem: 4,
            total_passed: 9,
            ..snapshot.clone()
        };
        let mut splitter_state = NodeState::default();
        let mut splitter_warnings = Vec::new();
        restore_node_control(
            &splitter,
            &dirty_splitter,
            &mut splitter_state,
            &mut splitter_warnings,
        );
        assert_eq!(splitter_state.window_quota, 0);
        assert_eq!(splitter_state.window_rem, 0);
        assert_eq!(splitter_state.total_passed, 0);
        assert!(
            splitter_warnings
                .iter()
                .any(|w| w.contains("未配置有效限流"))
                && splitter_warnings
                    .iter()
                    .any(|w| w.contains("未配置定量上限")),
            "不适用字段应清零并给出告警：{splitter_warnings:?}"
        );

        let mut no_rate = NodeState::default();
        let mut no_rate_snapshot = snapshot.clone();
        no_rate_snapshot.window_quota = 5;
        no_rate_snapshot.window_rem = 2;
        no_rate_snapshot.total_passed = 0;
        let mut no_rate_warnings = Vec::new();
        let unlimited = CompiledNode {
            rate_limit_per_min: None,
            ..admission.clone()
        };
        restore_node_control(
            &unlimited,
            &no_rate_snapshot,
            &mut no_rate,
            &mut no_rate_warnings,
        );
        assert_eq!(no_rate.window_quota, 0, "无限流配置时不得接受配额快照");
        assert_eq!(no_rate.window_rem, 0);
        assert!(
            no_rate_warnings
                .iter()
                .any(|w| w.contains("未配置有效限流")),
            "忽略无主窗口计数时应告警：{no_rate_warnings:?}"
        );
    }
}
