//! 实时游戏会话的布局与运行态编辑引擎。
//!
//! 职责边界：
//! - 承接全部局内建造、移动、旋转、删除、参数修改、暗管配对、路径铺设/拆分与手动塞取料；
//! - 所有修改均由 `GameActor` 单队列串行触发：运行态存取直接原地修改 `SimWorld`，
//!   静态布局与配置修改走「副本变更 → 单基地与地区级校验 → 物品结算与状态迁移 → 重编恢复」事务，
//!   校验不通过时不污染现有运行态。

mod path_ops;
mod state_migrate;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use aic_data::{
    BuildingId, BuildingMode, BuildingRole, CATALOG, ConduitFlow, Direction, FormationPolarity,
    ItemId, LogisticsKind, PlacementScope, PortFlow, PortKind, RegionId, WarehouseRole,
};
use aic_sim::factory::{
    BaseFactory, BuildingPlacement, ValidationReport, resolve_building_mode, validate_factory,
};
use aic_sim::world::{DeviceBufferPool, SimOptions};
use serde::{Deserialize, Deserializer, Serialize};

use crate::editor::path_ops::{
    SplitPathMigration, insert_path_with_bridges, remove_path_cell, remove_path_segment,
    split_path_for_logistics_replacement,
};
use crate::editor::state_migrate::{
    collect_device_solid_counts_from_snapshot, migrate_moved_building_snapshot,
    migrate_split_path_snapshot, refund_cleaned_device_solids, settle_deleted_building_snapshot,
    settle_deleted_path_segment_snapshot,
};
use crate::history::HistoryTracker;
use crate::runtime::GameRuntimeError;
use crate::runtime::session::{ActiveSession, RegionRuntime};
use crate::session::protocol::BaseLayoutUpdate;
use crate::session::telemetry::SessionTelemetry;

/// 反序列化三态可空补丁字段：字段缺省为 `None`（不改动），`null` 为 `Some(None)`（清空），有值为 `Some(Some(v))`。
fn deserialize_nullable_patch<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

/// 单台建筑配置补丁（仅提供的字段会被应用）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BuildingConfigPatch {
    /// 手动停机开关。
    #[serde(default)]
    pub disabled: Option<bool>,
    /// 运行模式（`null` 恢复为建筑默认模式）。
    #[serde(default, deserialize_with = "deserialize_nullable_patch")]
    pub mode: Option<Option<BuildingMode>>,
    /// 取货口出货物品或准入口过滤物品（`null` 清空；准入口清空物品时联清限速/定量/外部供料）。
    #[serde(default, deserialize_with = "deserialize_nullable_patch")]
    pub item: Option<Option<ItemId>>,
    /// 准入口限流速率（个/分钟，`null` 关闭限速）。
    #[serde(default, deserialize_with = "deserialize_nullable_patch")]
    pub rate: Option<Option<u32>>,
    /// 物品准入口定量通行上限（`null` 关闭定量）。
    #[serde(default, deserialize_with = "deserialize_nullable_patch")]
    pub limit: Option<Option<u32>>,
    /// 协议储存箱仓储模式开关。
    #[serde(default)]
    pub storage_mode: Option<bool>,
    /// 扩容反应池复数配方阻塞自动清槽开关。
    #[serde(default)]
    pub auto_clear: Option<bool>,
    /// 多路输出口选品增量补丁（值为 `null` 表示清空该输出口）。
    #[serde(default)]
    pub outputs: Option<BTreeMap<String, Option<ItemId>>>,
    /// 外部边界供料物品（`null` 清空）。
    #[serde(default, deserialize_with = "deserialize_nullable_patch")]
    pub source: Option<Option<ItemId>>,
    /// 未配对暗管入口外部排污开关。
    #[serde(default)]
    pub sink: Option<bool>,
    /// 明晦炉阵列极性列表。
    #[serde(default)]
    pub formations: Option<Vec<FormationPolarity>>,
}

/// 手动在地区共享总仓与设备缓存槽之间搬运或清空物品的操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum DeviceItemTransferOp {
    /// 从共享总仓向设备输入/共享缓存塞入指定件数固态物品。
    Deposit {
        /// 物品标识。
        item: ItemId,
        /// 请求塞入件数。
        count: u32,
    },
    /// 从设备缓存槽取回指定件数固态物品到共享总仓。
    Withdraw {
        /// 物品标识。
        item: ItemId,
        /// 请求取回件数。
        count: u32,
    },
    /// 清空设备缓存槽中该物品（固态按上限退总仓，液/气态直接清空）。
    Clear {
        /// 物品标识。
        item: ItemId,
    },
}

/// 局内实时编辑操作统一枚举（供 `GameRuntime` 与 WebSocket 上行消息共用）。
#[derive(Debug, Clone)]
pub enum EditOperation {
    /// 摆放建筑或 1×1 物流功能件（同通道路径格上放 1×1 功能件时自动打断替换）。
    PlaceBuilding {
        region: RegionId,
        zone: String,
        kind: BuildingId,
        pos: [u16; 2],
        rot: u16,
    },
    /// 移动并/或旋转已有建筑（含协议核心/次级核心）。
    MoveBuilding {
        region: RegionId,
        zone: String,
        pos: [u16; 2],
        kind: Option<BuildingId>,
        new_pos: [u16; 2],
        new_rot: u16,
    },
    /// 删除指定坐标处的建筑（拒绝删除协议核心/次级核心）。
    DeleteBuilding {
        region: RegionId,
        zone: String,
        pos: [u16; 2],
        kind: Option<BuildingId>,
    },
    /// 修改指定坐标处建筑的配置参数。
    UpdateBuildingConfig {
        region: RegionId,
        zone: String,
        pos: [u16; 2],
        kind: Option<BuildingId>,
        patch: BuildingConfigPatch,
    },
    /// 手动在共享总仓与设备缓存槽间塞料、取料或清空槽位（纯运行态操作，不触发重编）。
    TransferDeviceItem {
        region: RegionId,
        zone: String,
        pos: [u16; 2],
        pool: DeviceBufferPool,
        op: DeviceItemTransferOp,
    },
    /// 铺设一段正交传送带或高架管道路径。
    PlacePath {
        region: RegionId,
        zone: String,
        channel: PortKind,
        dir_in: Direction,
        dir_out: Direction,
        pts: Vec<[u16; 2]>,
    },
    /// 删除包含指定格的路径单格（中间断开时自动拆为两段合法路径）。
    DeletePathCell {
        region: RegionId,
        zone: String,
        channel: PortKind,
        cell: [u16; 2],
    },
    /// 删除包含指定格的整条连续路径段（不跨越物流功能件与建筑端口）。
    DeletePathSegment {
        region: RegionId,
        zone: String,
        channel: PortKind,
        cell: [u16; 2],
    },
    /// 配对基地内一组暗管入口与暗管出口。
    SetConduitLink {
        region: RegionId,
        zone: String,
        inlet_pos: [u16; 2],
        outlet_pos: [u16; 2],
    },
    /// 解除包含指定暗管端点的配对关系。
    RemoveConduitLink {
        region: RegionId,
        zone: String,
        pos: [u16; 2],
    },
}

/// 编辑执行结果：包含最新布局版本、可选的增量布局更新与视角检视坐标修正。
#[derive(Debug, Clone)]
pub struct EditOutcome {
    /// 执行完成后的会话布局版本号。
    pub layout_rev: u64,
    /// 若本次操作改变了静态布局或配置，则返回对应的基地增量更新消息。
    pub layout_update: Option<BaseLayoutUpdate>,
    /// 若建筑被移动，则通知视角将检视坐标由 `from` 同步到 `to`。
    pub inspect_moved: Option<([u16; 2], [u16; 2])>,
    /// 若建筑被删除，则通知视角在检视坐标匹配该位置时清空检视。
    pub inspect_removed: Option<[u16; 2]>,
}

/// 重编前的运行态迁移指令。
enum PendingStateMigration {
    /// 无特殊迁移（纯新增或暗管配对等）。
    None,
    /// 移动/旋转建筑。
    MoveBuilding {
        kind: BuildingId,
        old_pos: [u16; 2],
        new_pos: [u16; 2],
    },
    /// 删除建筑并退还固态缓存。
    DeleteBuilding { kind: BuildingId, pos: [u16; 2] },
    /// 路径被删除单格、在线替换或十字交叉自动桥接，需要逐条迁移存活格并退还被替换格。
    SplitPaths(Vec<SplitPathMigration>),
    /// 删除整条连续路径段并退还全段固态在途物品。
    DeletePathSegment {
        channel: PortKind,
        old_cells: Vec<[u16; 2]>,
    },
    /// 配置修改（若触发模式切换导致旧固态缓存被清洗，重编后退回总仓）。
    ConfigUpdate { kind: BuildingId, pos: [u16; 2] },
}

/// 在活跃会话上执行一条实时编辑命令。
pub(crate) fn apply_edit(
    session: &mut ActiveSession,
    op: EditOperation,
) -> Result<EditOutcome, GameRuntimeError> {
    if let EditOperation::TransferDeviceItem {
        region,
        zone,
        pos,
        pool,
        op,
    } = op
    {
        return apply_transfer_device_item(session, region, &zone, pos, pool, op);
    }

    let (region, zone) = target_region_and_zone(&op);
    let runtime = session.regions.get_mut(&region).ok_or_else(|| {
        GameRuntimeError::InvalidInput(format!("当前存档不存在地区：{}", region.as_str()))
    })?;
    let current_factory = runtime.bases.get(&zone).ok_or_else(|| {
        GameRuntimeError::InvalidInput(format!(
            "地区 {} 不存在基地：{zone}",
            CATALOG.region(region).name
        ))
    })?;

    let mut next_factory = current_factory.clone();
    let mut inspect_moved = None;
    let mut inspect_removed = None;
    let migration = match op {
        EditOperation::PlaceBuilding { kind, pos, rot, .. } => {
            validate_placeable_building(region, kind, rot)?;
            let split = split_path_for_logistics_replacement(&zone, &mut next_factory, kind, pos)
                .map_err(GameRuntimeError::InvalidInput)?;
            let mut placement = BuildingPlacement::new(kind, pos);
            placement.rot = rot;
            initialize_default_building_fields(&mut placement);
            next_factory.buildings.push(placement);
            match split {
                Some(split) => PendingStateMigration::SplitPaths(vec![split]),
                None => PendingStateMigration::None,
            }
        }
        EditOperation::MoveBuilding {
            pos,
            kind: target_kind,
            new_pos,
            new_rot,
            ..
        } => {
            validate_rotation(new_rot)?;
            let building = find_building_mut(&mut next_factory, pos, target_kind)?;
            let kind = building.kind;
            building.pos = new_pos;
            building.rot = new_rot;
            if pos != new_pos && matches!(CATALOG.building(kind).role, BuildingRole::Conduit { .. })
            {
                for pair in &mut next_factory.conduits {
                    if pair[0] == pos {
                        pair[0] = new_pos;
                    }
                    if pair[1] == pos {
                        pair[1] = new_pos;
                    }
                }
            }
            if pos != new_pos {
                inspect_moved = Some((pos, new_pos));
            }
            PendingStateMigration::MoveBuilding {
                kind,
                old_pos: pos,
                new_pos,
            }
        }
        EditOperation::DeleteBuilding {
            pos,
            kind: target_kind,
            ..
        } => {
            let idx = find_building_index(&next_factory, pos, target_kind)?;
            let kind = next_factory.buildings[idx].kind;
            if is_protocol_core(kind) {
                return Err(GameRuntimeError::InvalidInput(
                    "协议核心不可删除，但支持移动与旋转".to_string(),
                ));
            }
            next_factory.buildings.remove(idx);
            if matches!(CATALOG.building(kind).role, BuildingRole::Conduit { .. }) {
                next_factory
                    .conduits
                    .retain(|&[from, to]| from != pos && to != pos);
            }
            inspect_removed = Some(pos);
            PendingStateMigration::DeleteBuilding { kind, pos }
        }
        EditOperation::UpdateBuildingConfig {
            pos,
            kind: target_kind,
            patch,
            ..
        } => {
            let building = find_building_mut(&mut next_factory, pos, target_kind)?;
            let kind = building.kind;
            apply_config_patch(&zone, building, patch)?;
            PendingStateMigration::ConfigUpdate { kind, pos }
        }
        EditOperation::PlacePath {
            channel,
            dir_in,
            dir_out,
            pts,
            ..
        } => {
            if channel == PortKind::Pipe && !CATALOG.region(region).supports_pipes {
                return Err(GameRuntimeError::InvalidInput(format!(
                    "地区「{}」不支持管道物流",
                    CATALOG.region(region).name
                )));
            }
            if pts.is_empty() {
                return Err(GameRuntimeError::InvalidInput(
                    "路径拐点列表不能为空".to_string(),
                ));
            }
            let splits =
                insert_path_with_bridges(&zone, &mut next_factory, channel, dir_in, dir_out, pts)
                    .map_err(GameRuntimeError::InvalidInput)?;
            if splits.is_empty() {
                PendingStateMigration::None
            } else {
                PendingStateMigration::SplitPaths(splits)
            }
        }
        EditOperation::DeletePathCell { channel, cell, .. } => {
            let split = remove_path_cell(&zone, &mut next_factory, channel, cell)
                .map_err(GameRuntimeError::InvalidInput)?;
            PendingStateMigration::SplitPaths(vec![split])
        }
        EditOperation::DeletePathSegment { channel, cell, .. } => {
            let old_cells = remove_path_segment(&zone, &mut next_factory, channel, cell)
                .map_err(GameRuntimeError::InvalidInput)?;
            PendingStateMigration::DeletePathSegment { channel, old_cells }
        }
        EditOperation::SetConduitLink {
            inlet_pos,
            outlet_pos,
            ..
        } => {
            apply_set_conduit_link(&mut next_factory, inlet_pos, outlet_pos)?;
            PendingStateMigration::None
        }
        EditOperation::RemoveConduitLink { pos, .. } => {
            let before = next_factory.conduits.len();
            next_factory
                .conduits
                .retain(|&[from, to]| from != pos && to != pos);
            if next_factory.conduits.len() == before {
                return Err(GameRuntimeError::InvalidInput(format!(
                    "坐标 ({},{}) 处没有已配对的暗管连接",
                    pos[0], pos[1]
                )));
            }
            PendingStateMigration::None
        }
        EditOperation::TransferDeviceItem { .. } => unreachable!(),
    };

    let validation = commit_base_factory_edit(runtime, &zone, next_factory, migration)?;
    session.layout_rev = session.layout_rev.saturating_add(1);
    let factory = runtime.bases[&zone].clone();
    let layout_update = BaseLayoutUpdate {
        session_id: session.session_id.clone(),
        layout_rev: session.layout_rev,
        region,
        zone,
        factory,
        validation,
    };

    Ok(EditOutcome {
        layout_rev: session.layout_rev,
        layout_update: Some(layout_update),
        inspect_moved,
        inspect_removed,
    })
}

/// 纯运行态操作：在地区共享总仓与指定设备缓存槽间手动塞料、取料或清空槽位。
fn apply_transfer_device_item(
    session: &mut ActiveSession,
    region: RegionId,
    zone: &str,
    pos: [u16; 2],
    pool: DeviceBufferPool,
    op: DeviceItemTransferOp,
) -> Result<EditOutcome, GameRuntimeError> {
    let runtime = session.regions.get_mut(&region).ok_or_else(|| {
        GameRuntimeError::InvalidInput(format!("当前存档不存在地区：{}", region.as_str()))
    })?;
    if !runtime.bases.contains_key(zone) {
        return Err(GameRuntimeError::InvalidInput(format!(
            "地区 {} 不存在基地：{zone}",
            CATALOG.region(region).name
        )));
    }
    let transfer_result = match op {
        DeviceItemTransferOp::Deposit { item, count } => {
            if pool != DeviceBufferPool::Input {
                Err("仅支持向设备的输入或共享缓存槽塞入物品".to_string())
            } else {
                runtime.world.deposit_to_device(zone, pos, item, count)
            }
        }
        DeviceItemTransferOp::Withdraw { item, count } => runtime
            .world
            .withdraw_from_device(zone, pos, pool, item, count),
        DeviceItemTransferOp::Clear { item } => {
            runtime.world.clear_device_slot(zone, pos, pool, item)
        }
    };
    transfer_result.map_err(GameRuntimeError::InvalidInput)?;
    Ok(EditOutcome {
        layout_rev: session.layout_rev,
        layout_update: None,
        inspect_moved: None,
        inspect_removed: None,
    })
}

/// 校验新工厂布局与地区级建筑数量上限，完成物品结算、拓扑重编与运行态无损恢复。
fn commit_base_factory_edit(
    runtime: &mut RegionRuntime,
    zone: &str,
    next_factory: BaseFactory,
    migration: PendingStateMigration,
) -> Result<ValidationReport, GameRuntimeError> {
    let region = runtime.region;
    let base_def = CATALOG.base(region, zone).ok_or_else(|| {
        GameRuntimeError::InvalidInput(format!(
            "地区 {} 不存在基地：{zone}",
            CATALOG.region(region).name
        ))
    })?;

    // 1. 先执行单基地静态校验（越界、高度碰撞、存取线硬校验、端口与配置合法性等）。
    let base_validation = validate_factory(base_def, &next_factory)
        .map_err(|err| GameRuntimeError::InvalidInput(err.to_string()))?;
    if !base_validation.is_valid() {
        let first = base_validation
            .errors()
            .first()
            .copied()
            .unwrap_or("基地布局校验未通过");
        return Err(GameRuntimeError::InvalidInput(first.to_string()));
    }

    // 2. 校验地区级建筑数量上限（例如武陵全区天有洪炉 ≤ 16 台）。
    let mut next_validations = runtime.validations.clone();
    if let Some(slot) = next_validations
        .iter_mut()
        .find(|report| report.zone == zone)
    {
        *slot = base_validation.clone();
    } else {
        next_validations.push(base_validation.clone());
    }
    validate_region_building_limits(region, &next_validations)?;

    // 3. 捕获当前运行态快照，按本次操作类型完成锚点迁移与拆迁物品结算。
    let warehouse_cap = runtime.world.warehouse_cap();
    let mut next_bases = runtime.bases.clone();
    next_bases.insert(zone.to_string(), next_factory);
    let mut region_save = runtime.world.capture_save(next_bases);
    let mut config_before_solids: Option<([u16; 2], BTreeMap<ItemId, u64>)> = None;

    if let Some(snapshot) = region_save.runtime.as_mut() {
        match &migration {
            PendingStateMigration::None => {}
            PendingStateMigration::MoveBuilding {
                kind,
                old_pos,
                new_pos,
            } => {
                migrate_moved_building_snapshot(snapshot, zone, *kind, *old_pos, *new_pos);
            }
            PendingStateMigration::DeleteBuilding { kind, pos } => {
                settle_deleted_building_snapshot(
                    &mut region_save.warehouse,
                    warehouse_cap,
                    snapshot,
                    zone,
                    *kind,
                    *pos,
                );
            }
            PendingStateMigration::SplitPaths(splits) => {
                for split in splits {
                    migrate_split_path_snapshot(
                        &mut region_save.warehouse,
                        warehouse_cap,
                        snapshot,
                        zone,
                        split,
                    );
                }
            }
            PendingStateMigration::DeletePathSegment { channel, old_cells } => {
                settle_deleted_path_segment_snapshot(
                    &mut region_save.warehouse,
                    warehouse_cap,
                    snapshot,
                    zone,
                    *channel,
                    old_cells,
                );
            }
            PendingStateMigration::ConfigUpdate { kind, pos } => {
                let solids = collect_device_solid_counts_from_snapshot(snapshot, zone, *kind, *pos);
                config_before_solids = Some((*pos, solids));
            }
        }
    }

    // 4. 以新布局编译并恢复物理世界；若模式切换清洗掉了旧固态缓存，自动退回总仓。
    let next_bases = region_save.bases.clone();
    let mut next_world = region_save
        .into_world(SimOptions {
            stop_on_blackout: false,
            ..SimOptions::default()
        })
        .map_err(|err| GameRuntimeError::InvalidInput(err.to_string()))?;

    if let Some((pos, before_solids)) = config_before_solids {
        refund_cleaned_device_solids(&mut next_world, zone, pos, &before_solids);
    }

    // 5. 重绑历史采样器基线（保留半分钟累计与三档历史）并刷新观测层。
    let next_history = HistoryTracker::new(runtime.history.history().clone(), &next_world);
    let next_telemetry = SessionTelemetry::new(&next_world);

    runtime.bases = next_bases;
    runtime.validations = next_validations;
    runtime.world = next_world;
    runtime.history = next_history;
    runtime.telemetry = next_telemetry;

    Ok(base_validation)
}

/// 校验全地区所有基地合计的建筑数量上限（如武陵全区天有洪炉 ≤ 16 台）。
fn validate_region_building_limits(
    region: RegionId,
    validations: &[ValidationReport],
) -> Result<(), GameRuntimeError> {
    let region_def = CATALOG.region(region);
    for &(kind, limit) in region_def.building_limits {
        let total: u32 = validations
            .iter()
            .map(|report| report.building_counts.get(&kind).copied().unwrap_or(0))
            .sum();
        if total > limit {
            return Err(GameRuntimeError::InvalidInput(format!(
                "地区「{}」的{}总数量 {total} 超出上限 {limit}",
                region_def.name,
                CATALOG.building(kind).name
            )));
        }
    }
    Ok(())
}

/// 提取操作目标 `(region, zone)`。
fn target_region_and_zone(op: &EditOperation) -> (RegionId, String) {
    match op {
        EditOperation::PlaceBuilding { region, zone, .. }
        | EditOperation::MoveBuilding { region, zone, .. }
        | EditOperation::DeleteBuilding { region, zone, .. }
        | EditOperation::UpdateBuildingConfig { region, zone, .. }
        | EditOperation::TransferDeviceItem { region, zone, .. }
        | EditOperation::PlacePath { region, zone, .. }
        | EditOperation::DeletePathCell { region, zone, .. }
        | EditOperation::DeletePathSegment { region, zone, .. }
        | EditOperation::SetConduitLink { region, zone, .. }
        | EditOperation::RemoveConduitLink { region, zone, .. } => (*region, zone.clone()),
    }
}

/// 判断建筑是否为受保护的协议核心 / 次级协议核心。
pub(crate) fn is_protocol_core(kind: BuildingId) -> bool {
    matches!(
        CATALOG.building(kind).role,
        BuildingRole::Warehouse(WarehouseRole::Core)
    )
}

/// 校验旋转角度合法性。
fn validate_rotation(rot: u16) -> Result<(), GameRuntimeError> {
    if matches!(rot, 0 | 90 | 180 | 270) {
        Ok(())
    } else {
        Err(GameRuntimeError::InvalidInput(format!(
            "非法旋转角 {rot}°，仅支持 0 / 90 / 180 / 270"
        )))
    }
}

/// 校验目标建筑原型是否允许在基地内新建摆放。
fn validate_placeable_building(
    region: RegionId,
    kind: BuildingId,
    rot: u16,
) -> Result<(), GameRuntimeError> {
    validate_rotation(rot)?;
    let def = CATALOG.building(kind);
    if is_protocol_core(kind) {
        return Err(GameRuntimeError::InvalidInput(
            "协议核心每座基地固定保留一台，不能额外建造".to_string(),
        ));
    }
    if matches!(def.role, BuildingRole::VirtualFormation) {
        return Err(GameRuntimeError::InvalidInput(format!(
            "{} 是阵列虚拟占位，不能手动摆放",
            def.name
        )));
    }
    if matches!(
        def.role,
        BuildingRole::Logistics {
            kind: LogisticsKind::Path,
            ..
        }
    ) {
        return Err(GameRuntimeError::InvalidInput(format!(
            "{} 请使用路径铺设命令创建",
            def.name
        )));
    }
    if def.placement == PlacementScope::Field {
        return Err(GameRuntimeError::InvalidInput(format!(
            "{} 仅允许摆放在野外资源带，不能摆放在基地内",
            def.name
        )));
    }
    let region_def = CATALOG.region(region);
    if !region_def.supports_pipes
        && (def.is_pipe_layer() || matches!(def.role, BuildingRole::Conduit { .. }))
    {
        return Err(GameRuntimeError::InvalidInput(format!(
            "地区「{}」不支持管道物流，无法摆放{}",
            region_def.name, def.name
        )));
    }
    if !region_def.supports_gas_environment && matches!(def.role, BuildingRole::EnvironmentEmitter)
    {
        return Err(GameRuntimeError::InvalidInput(format!(
            "地区「{}」不支持气体环境设备，无法摆放{}",
            region_def.name, def.name
        )));
    }
    if !region_def.supports_formations && matches!(def.role, BuildingRole::FormationEmitter) {
        return Err(GameRuntimeError::InvalidInput(format!(
            "地区「{}」不支持明晦阵列设备，无法摆放{}",
            region_def.name, def.name
        )));
    }
    Ok(())
}

/// 为新摆放的特殊建筑初始化合法默认配置（如明晦炉默认极性为明）。
fn initialize_default_building_fields(placement: &mut BuildingPlacement) {
    let def = CATALOG.building(placement.kind);
    let formation_slots = def
        .ranges
        .iter()
        .filter(|range| matches!(range.effect, aic_data::RangeEffect::FormationZone { .. }))
        .count();
    if formation_slots > 0 && placement.formations.is_empty() {
        placement.formations = vec![FormationPolarity::Light; formation_slots];
    }
}

/// 查找指定坐标与可选原型匹配的建筑下标（兼容地面与悬空同格叠放）。
fn find_building_index(
    factory: &BaseFactory,
    pos: [u16; 2],
    kind: Option<BuildingId>,
) -> Result<usize, GameRuntimeError> {
    factory
        .buildings
        .iter()
        .position(|b| b.pos == pos && kind.is_none_or(|target| b.kind == target))
        .ok_or_else(|| {
            GameRuntimeError::InvalidInput(format!("坐标 ({},{}) 处未找到目标建筑", pos[0], pos[1]))
        })
}

/// 查找指定坐标与可选原型匹配的建筑可变引用。
fn find_building_mut(
    factory: &mut BaseFactory,
    pos: [u16; 2],
    kind: Option<BuildingId>,
) -> Result<&mut BuildingPlacement, GameRuntimeError> {
    let idx = find_building_index(factory, pos, kind)?;
    Ok(&mut factory.buildings[idx])
}

/// 将补丁应用到建筑实例，并处理联动字段清洗（如清空准入口物品时联清限速/定量/外供）。
fn apply_config_patch(
    zone: &str,
    building: &mut BuildingPlacement,
    patch: BuildingConfigPatch,
) -> Result<(), GameRuntimeError> {
    let def = CATALOG.building(building.kind);
    let is_admission = matches!(
        def.role,
        BuildingRole::Logistics {
            kind: LogisticsKind::Admission,
            ..
        }
    );

    if let Some(disabled) = patch.disabled {
        building.disabled = disabled;
    }
    if let Some(mode_opt) = patch.mode {
        building.mode = mode_opt.filter(|&mode| mode != def.default_mode());
        let resolved_mode = resolve_building_mode(zone, building)
            .map_err(|err| GameRuntimeError::InvalidInput(err.to_string()))?;
        // 切换模式后清理不再属于当前模式的输出口选品。
        building.outputs.retain(|slot, _| {
            def.ports.iter().any(|port| {
                port.flow == PortFlow::Output
                    && port.slot == Some(slot.as_str())
                    && (port.mode.is_none() || port.mode == Some(resolved_mode))
            })
        });
    }
    if let Some(item_opt) = patch.item {
        building.item = item_opt;
        if is_admission && item_opt.is_none() {
            building.rate = None;
            building.limit = None;
            building.source = None;
        }
    }
    if let Some(rate_opt) = patch.rate {
        building.rate = rate_opt;
    }
    if let Some(limit_opt) = patch.limit {
        building.limit = limit_opt;
    }
    if let Some(storage_mode) = patch.storage_mode {
        building.storage_mode = storage_mode;
    }
    if let Some(auto_clear) = patch.auto_clear {
        building.auto_clear = auto_clear;
    }
    if let Some(outputs) = patch.outputs {
        for (slot, item_opt) in outputs {
            match item_opt {
                Some(item) => {
                    building.outputs.insert(slot, item);
                }
                None => {
                    building.outputs.remove(&slot);
                }
            }
        }
    }
    if let Some(source_opt) = patch.source {
        building.source = source_opt;
        // 准入口配置外部供料时，若过滤物品与供料一致且尚未设置，自动同步过滤物品。
        if is_admission
            && let Some(item) = source_opt
            && building.item.is_none()
        {
            building.item = Some(item);
        }
    }
    if let Some(sink) = patch.sink {
        building.sink = sink;
    }
    if let Some(formations) = patch.formations {
        building.formations = formations;
    }
    Ok(())
}

/// 在基地内建立一组暗管入口与暗管出口的配对关系（自动替换两端原有的旧配对并清掉外排/外供标记）。
fn apply_set_conduit_link(
    factory: &mut BaseFactory,
    inlet_pos: [u16; 2],
    outlet_pos: [u16; 2],
) -> Result<(), GameRuntimeError> {
    let inlet_idx = find_building_index(factory, inlet_pos, None)?;
    let outlet_idx = find_building_index(factory, outlet_pos, None)?;

    let inlet_ok = matches!(
        CATALOG.building(factory.buildings[inlet_idx].kind).role,
        BuildingRole::Conduit {
            flow: ConduitFlow::Inlet,
            ..
        }
    );
    if !inlet_ok {
        return Err(GameRuntimeError::InvalidInput(format!(
            "坐标 ({},{}) 不是暗管入口",
            inlet_pos[0], inlet_pos[1]
        )));
    }
    let outlet_ok = matches!(
        CATALOG.building(factory.buildings[outlet_idx].kind).role,
        BuildingRole::Conduit {
            flow: ConduitFlow::Outlet,
            ..
        }
    );
    if !outlet_ok {
        return Err(GameRuntimeError::InvalidInput(format!(
            "坐标 ({},{}) 不是暗管出口",
            outlet_pos[0], outlet_pos[1]
        )));
    }

    factory.conduits.retain(|&[from, to]| {
        from != inlet_pos && to != outlet_pos && from != outlet_pos && to != inlet_pos
    });
    factory.buildings[inlet_idx].sink = false;
    factory.buildings[outlet_idx].source = None;
    factory.conduits.push([inlet_pos, outlet_pos]);
    Ok(())
}
