//! 单一所有者状态机任务 [`GameActor`]：串行执行全部存档事务、时钟推进与单连接控制。

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use aic_data::{CATALOG, ItemId, RegionId};
use aic_sim::RegionSave;
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;

use crate::editor::{EditOperation, EditOutcome, apply_edit};
use crate::history::RegionHistory;
use crate::library::BlueprintCache;
use crate::production::{ProductionReport, build_production_report};
use crate::runtime::handle::Command;
use crate::runtime::session::{ActiveSession, build_active_session};
use crate::runtime::{
    CreateSaveOutcome, CreateSaveParams, GameRuntimeError, MAX_MANUAL_STEP_TICKS, SaveSeedMode,
    SaveSessionOutcome, is_valid_speed, tick_interval_for_speed,
};
use crate::saves::{
    AUTO_SAVE_INTERVAL_SECS, LoadedSnapshot, SaveSnapshotKind, SaveStore, SnapshotDraft,
};
use crate::session::protocol::{ClientMessage, ServerMessage, SessionLayout, ViewSubscription};

/// 当前唯一活跃的 WebSocket 连接。
struct WsConnection {
    /// 连接标识。
    id: u64,
    /// 向该连接发送消息的队列。
    outbound: mpsc::UnboundedSender<ServerMessage>,
    /// 新连接接管时通知旧连接退出。
    kick: oneshot::Sender<()>,
}

/// 独占全部游戏运行态的状态所有者。
pub(crate) struct GameActor {
    /// 存档存储（只在该任务内使用）。
    store: SaveStore,
    /// 蓝图目录缓存。
    blueprint_cache: Arc<BlueprintCache>,
    /// 当前活跃会话。
    active: Option<ActiveSession>,
    /// 当前连接的订阅视角。
    view: Option<ViewSubscription>,
    /// 当前唯一活跃连接。
    connection: Option<WsConnection>,
    /// 下一个自动推进的到期时刻。
    tick_deadline: Option<Instant>,
    /// 下一次自动存档的到期时刻。
    auto_save_deadline: Option<Instant>,
    /// 下一个连接标识。
    next_conn_id: u64,
}

impl GameActor {
    /// 创建空闲所有者。
    pub(crate) fn new(store: SaveStore, blueprint_cache: Arc<BlueprintCache>) -> Self {
        Self {
            store,
            blueprint_cache,
            active: None,
            view: None,
            connection: None,
            tick_deadline: None,
            auto_save_deadline: None,
            next_conn_id: 0,
        }
    }

    /// 事件循环：命令、推进与自动存档共用同一条串行执行路径。
    pub(crate) async fn run(mut self, mut commands: mpsc::UnboundedReceiver<Command>) {
        loop {
            let tick_deadline = self.tick_deadline;
            let auto_save_deadline = self.auto_save_deadline;
            tokio::select! {
                command = commands.recv() => {
                    let Some(command) = command else { break };
                    self.handle_command(command).await;
                }
                _ = wait_until(tick_deadline) => self.tick_once(),
                _ = wait_until(auto_save_deadline) => self.auto_save().await,
            }
        }
    }

    /// 处理一条命令。磁盘操作由阻塞线程池完成，完成前本任务不处理任何其他命令。
    async fn handle_command(&mut self, command: Command) {
        match command {
            Command::ListSaves(reply) => {
                let store = self.store.clone();
                let result = in_blocking("扫描存档", move || {
                    store.list().map_err(GameRuntimeError::from)
                })
                .await;
                let _ = reply.send(result);
            }
            Command::GetSaveDetail { save_id, reply } => {
                let store = self.store.clone();
                let result = in_blocking("读取存档详情", move || {
                    store.get_detail(&save_id).map_err(GameRuntimeError::from)
                })
                .await;
                let _ = reply.send(result);
            }
            Command::CreateSave { params, reply } => {
                let result = self.create_save(params).await;
                let _ = reply.send(result);
            }
            Command::LoadSave {
                save_id,
                snapshot_id,
                paused,
                reply,
            } => {
                let result = self.load_save(save_id, snapshot_id, paused).await;
                let _ = reply.send(result);
            }
            Command::SaveActive { label, reply } => {
                let label = label
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty())
                    .unwrap_or_else(|| "手动保存".to_string());
                let result = self
                    .append_current_snapshot(&label, SaveSnapshotKind::Manual)
                    .await
                    .map(|(session_id, loaded)| SaveSessionOutcome {
                        session_id,
                        slot: loaded.slot,
                        snapshot: loaded.snapshot,
                    });
                let _ = reply.send(result);
            }
            Command::RenameSave {
                save_id,
                new_name,
                reply,
            } => {
                let store = self.store.clone();
                let active_save_id = save_id.clone();
                let result = in_blocking("重命名存档", move || {
                    store
                        .rename(&save_id, &new_name)
                        .map_err(GameRuntimeError::from)
                })
                .await;
                if let Ok(slot) = &result
                    && let Some(active) = self.active.as_mut()
                    && active.save_id.as_deref() == Some(active_save_id.as_str())
                {
                    active.save_name = slot.name.clone();
                }
                let _ = reply.send(result);
            }
            Command::DeleteSave { save_id, reply } => {
                let result = if self
                    .active
                    .as_ref()
                    .is_some_and(|active| active.save_id.as_deref() == Some(save_id.as_str()))
                {
                    Err(GameRuntimeError::InvalidInput(
                        "当前正在游玩该存档，请先退出当前会话后再删除".to_string(),
                    ))
                } else {
                    let store = self.store.clone();
                    in_blocking("删除存档", move || {
                        store.delete_save(&save_id).map_err(GameRuntimeError::from)
                    })
                    .await
                };
                let _ = reply.send(result);
            }
            Command::DeleteSnapshot {
                save_id,
                snapshot_id,
                reply,
            } => {
                let store = self.store.clone();
                let result = in_blocking("删除快照", move || {
                    store
                        .delete_snapshot(&save_id, &snapshot_id)
                        .map_err(GameRuntimeError::from)
                })
                .await;
                let _ = reply.send(result);
            }
            Command::CloseSession(reply) => {
                let result = self.close_session().await;
                let _ = reply.send(result);
            }
            Command::Layout(reply) => {
                let _ = reply.send(Ok(self.active.as_ref().map(ActiveSession::project_layout)));
            }
            Command::StepTicks { ticks, reply } => {
                let _ = reply.send(self.step_ticks_inner(ticks));
            }
            Command::SetPlayback {
                paused,
                speed,
                reply,
            } => {
                let _ = reply.send(self.set_playback_inner(paused, speed));
            }
            Command::AdjustWarehouse {
                region,
                item,
                set,
                delta,
                reply,
            } => {
                let _ = reply.send(self.adjust_warehouse_inner(region, item, set, delta));
            }
            Command::ApplyEdit { op, reply } => {
                let result = self.apply_edit_inner(op);
                if let Ok(outcome) = &result {
                    if let Some(update) = outcome.layout_update.clone() {
                        self.send_message(ServerMessage::LayoutUpdated(Box::new(update)));
                    }
                    self.send_frame();
                }
                let _ = reply.send(result);
            }
            Command::RegionHistory { region, reply } => {
                let history = self
                    .active
                    .as_ref()
                    .and_then(|active| active.regions.get(&region))
                    .map(|runtime| runtime.history.history().clone());
                let _ = reply.send(Ok(history));
            }
            Command::ProductionReport { region, reply } => {
                let _ = reply.send(self.production_report_inner(region));
            }
            Command::CaptureState(reply) => {
                let result = self
                    .active
                    .as_ref()
                    .map(ActiveSession::capture_state)
                    .ok_or_else(|| {
                        GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string())
                    });
                let _ = reply.send(result);
            }
            Command::ConnectWs {
                outbound,
                kick,
                reply,
            } => {
                let conn_id = self.next_conn_id;
                self.next_conn_id = self.next_conn_id.wrapping_add(1);
                if let Some(old) = self.connection.take() {
                    let _ = old.kick.send(());
                }
                self.connection = Some(WsConnection {
                    id: conn_id,
                    outbound,
                    kick,
                });
                self.view = self.active.as_ref().map(ActiveSession::default_view);
                self.send_initial_state();
                let _ = reply.send(Ok(conn_id));
            }
            Command::DisconnectWs { conn_id } => {
                if self
                    .connection
                    .as_ref()
                    .is_some_and(|connection| connection.id == conn_id)
                {
                    self.connection = None;
                    self.view = None;
                }
            }
            Command::WsMessage { conn_id, message } => self.handle_ws_message(conn_id, message),
        }
    }

    /// 创建新存档，并按请求立即激活。
    async fn create_save(
        &mut self,
        params: CreateSaveParams,
    ) -> Result<CreateSaveOutcome, GameRuntimeError> {
        let CreateSaveParams {
            name,
            active_region,
            seed,
            region_seeds,
            builtin_blueprints_dir,
            load,
            paused,
        } = params;

        if load && self.active.is_some() {
            self.append_current_snapshot("切换前保存", SaveSnapshotKind::Manual)
                .await?;
        }

        let store = self.store.clone();
        let cache = Arc::clone(&self.blueprint_cache);
        let loaded = in_blocking("创建存档", move || {
            let mut regions = BTreeMap::new();
            let mut histories = BTreeMap::new();
            let mut active_zones = BTreeMap::new();
            for region_def in CATALOG.regions() {
                let region = region_def.id;
                let seed_mode = region_seeds.get(&region).copied().unwrap_or(seed);
                let save = match seed_mode {
                    SaveSeedMode::Blank => RegionSave::new_blank_region(region),
                    SaveSeedMode::Blueprint => {
                        if !builtin_blueprints_dir.is_dir() {
                            return Err(GameRuntimeError::NotFound(
                                "未找到内置蓝图目录".to_string(),
                            ));
                        }
                        cache
                            .load_region_seed(region, &builtin_blueprints_dir)
                            .map_err(GameRuntimeError::Storage)?
                    }
                };
                let default_zone = save
                    .ordered_bases()
                    .ok()
                    .and_then(|bases| bases.first().map(|(base, _)| base.zone.to_string()))
                    .unwrap_or_else(|| region_def.bases[0].zone.to_string());
                active_zones.insert(region, default_zone);
                regions.insert(region, save);
                histories.insert(region, RegionHistory::default());
            }
            let draft = SnapshotDraft {
                kind: SaveSnapshotKind::Manual,
                label: Some("初始建档".to_string()),
                active_region,
                active_zones,
                regions,
                histories,
                favorite_items: BTreeSet::new(),
                tick: 0,
            };
            store
                .create_save(name, draft)
                .map_err(GameRuntimeError::from)
        })
        .await?;

        let slot = loaded.slot.clone();
        let snapshot = loaded.snapshot.clone();
        let session = if load {
            Some(self.activate_loaded(loaded, paused).await?)
        } else {
            None
        };
        Ok(CreateSaveOutcome {
            slot,
            snapshot,
            session,
        })
    }

    /// 加载指定存档；同存档的“加载最新”是幂等操作，显式快照才执行回档式切档。
    async fn load_save(
        &mut self,
        save_id: String,
        snapshot_id: Option<String>,
        paused: bool,
    ) -> Result<SessionLayout, GameRuntimeError> {
        if snapshot_id.is_none()
            && self
                .active
                .as_ref()
                .is_some_and(|active| active.save_id.as_deref() == Some(save_id.as_str()))
        {
            return self
                .active
                .as_ref()
                .map(ActiveSession::project_layout)
                .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()));
        }

        if self.active.is_some() {
            self.append_current_snapshot("切换前保存", SaveSnapshotKind::Manual)
                .await?;
        }
        let store = self.store.clone();
        let loaded = in_blocking("读取存档", move || {
            store
                .load(&save_id, snapshot_id.as_deref())
                .map_err(GameRuntimeError::from)
        })
        .await?;
        self.activate_loaded(loaded, paused).await
    }

    /// 把已读入的整游状态编译为活跃会话并通知当前连接。
    async fn activate_loaded(
        &mut self,
        loaded: LoadedSnapshot,
        paused: bool,
    ) -> Result<SessionLayout, GameRuntimeError> {
        let active = in_blocking("激活游戏会话", move || {
            build_active_session(loaded, paused)
        })
        .await?;
        let layout = active.project_layout();
        self.active = Some(active);
        self.view = self.active.as_ref().map(ActiveSession::default_view);
        self.reset_timers();
        self.send_initial_state();
        Ok(layout)
    }

    /// 保存当前会话并按指定类型追加一条快照。
    async fn append_current_snapshot(
        &mut self,
        label: &str,
        kind: SaveSnapshotKind,
    ) -> Result<(String, LoadedSnapshot), GameRuntimeError> {
        let captured = self
            .active
            .as_ref()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?
            .capture_state();
        let session_id = captured.session_id.clone();
        let save_id = captured.save_id.clone().ok_or_else(|| {
            GameRuntimeError::InvalidInput("当前存档已不存在，无法保存".to_string())
        })?;
        let draft = captured.into_draft(kind, Some(label.to_string()));
        let store = self.store.clone();
        let loaded = in_blocking("保存存档", move || {
            store
                .append_snapshot(&save_id, draft)
                .map_err(GameRuntimeError::from)
        })
        .await?;
        Ok((session_id, loaded))
    }

    /// 保存当前会话的退出前快照并回到空闲态。
    async fn close_session(&mut self) -> Result<(), GameRuntimeError> {
        if self.active.is_none() {
            return Ok(());
        }
        self.append_current_snapshot("退出前保存", SaveSnapshotKind::Manual)
            .await?;
        self.active = None;
        self.view = None;
        self.tick_deadline = None;
        self.auto_save_deadline = None;
        self.send_message(ServerMessage::Idle);
        Ok(())
    }

    /// 重新计算推进与自动存档的下一截止时间。
    fn reset_timers(&mut self) {
        let now = Instant::now();
        self.tick_deadline = self
            .active
            .as_ref()
            .filter(|active| !active.paused)
            .map(|active| now + tick_interval_for_speed(active.speed));
        self.auto_save_deadline = self
            .active
            .as_ref()
            .map(|_| now + Duration::from_secs(AUTO_SAVE_INTERVAL_SECS));
    }

    /// 推进 1 拍并安排下一拍。
    fn tick_once(&mut self) {
        let Some(active) = self.active.as_mut() else {
            self.tick_deadline = None;
            return;
        };
        if active.paused {
            self.tick_deadline = None;
            return;
        }
        active.step_all_regions_once();
        self.tick_deadline = Some(Instant::now() + tick_interval_for_speed(active.speed));
        self.send_frame();
    }

    /// 自动存档到点后写盘，并通知当前连接。
    async fn auto_save(&mut self) {
        if self.active.is_none() {
            self.auto_save_deadline = None;
            return;
        }
        match self
            .append_current_snapshot("自动存档", SaveSnapshotKind::Auto)
            .await
        {
            Ok((_, loaded)) => {
                self.send_message(ServerMessage::AutoSaved {
                    save_id: loaded.slot.id,
                    snapshot_id: loaded.snapshot.id,
                    tick: loaded.snapshot.tick,
                });
            }
            Err(err) => tracing::warn!("后台自动存档失败：{err}"),
        }
        self.auto_save_deadline =
            Some(Instant::now() + Duration::from_secs(AUTO_SAVE_INTERVAL_SECS));
    }

    /// 修改订阅视角并记录默认地区/基地。
    fn resolve_subscription(
        &mut self,
        region: RegionId,
        zone: Option<&str>,
        inspect: Option<[u16; 2]>,
    ) -> Result<(ViewSubscription, u64), GameRuntimeError> {
        let active = self
            .active
            .as_mut()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?;
        let target = active.regions.get_mut(&region).ok_or_else(|| {
            GameRuntimeError::InvalidInput(format!("当前存档不存在地区：{}", region.as_str()))
        })?;
        let resolved_zone = match zone {
            Some(zone) => {
                if !target.ordered_zones.iter().any(|value| value == zone) {
                    return Err(GameRuntimeError::InvalidInput(format!(
                        "地区 {} 不存在基地：{zone}",
                        CATALOG.region(region).name
                    )));
                }
                zone.to_string()
            }
            None => target.last_zone.clone(),
        };
        target.last_zone = resolved_zone.clone();
        active.last_region = region;
        Ok((
            ViewSubscription {
                region,
                zone: resolved_zone,
                inspect,
            },
            active.layout_rev,
        ))
    }

    /// 应用播放控制。
    fn set_playback_inner(
        &mut self,
        paused: Option<bool>,
        speed: Option<u8>,
    ) -> Result<u64, GameRuntimeError> {
        if let Some(speed) = speed
            && !is_valid_speed(speed)
        {
            return Err(GameRuntimeError::InvalidInput(format!(
                "不支持的倍速值 {speed}，仅支持 1 / 2 / 4"
            )));
        }
        let active = self
            .active
            .as_mut()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?;
        let changed_speed = speed.is_some();
        if let Some(paused) = paused {
            active.paused = paused;
        }
        if let Some(speed) = speed {
            active.speed = speed;
        }
        let layout_rev = active.layout_rev;
        if active.paused {
            self.tick_deadline = None;
        } else if changed_speed || paused.is_some() || self.tick_deadline.is_none() {
            self.tick_deadline = Some(Instant::now() + tick_interval_for_speed(active.speed));
        }
        Ok(layout_rev)
    }

    /// 手动推进指定拍数。
    fn step_ticks_inner(&mut self, ticks: u32) -> Result<u64, GameRuntimeError> {
        if ticks == 0 || ticks > MAX_MANUAL_STEP_TICKS {
            return Err(GameRuntimeError::InvalidInput(format!(
                "单次步进拍数必须在 1..={MAX_MANUAL_STEP_TICKS} 之间"
            )));
        }
        let active = self
            .active
            .as_mut()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?;
        for _ in 0..ticks {
            active.step_all_regions_once();
        }
        Ok(active.layout_rev)
    }

    /// 在活跃会话上执行实时编辑，并同步修正当前检视坐标。
    fn apply_edit_inner(&mut self, op: EditOperation) -> Result<EditOutcome, GameRuntimeError> {
        let active = self
            .active
            .as_mut()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?;
        let outcome = apply_edit(active, op)?;
        if let Some(view) = self.view.as_mut()
            && let Some(update) = &outcome.layout_update
            && view.region == update.region
            && view.zone == update.zone
        {
            if let Some((from, to)) = outcome.inspect_moved
                && view.inspect == Some(from)
            {
                view.inspect = Some(to);
            }
            if let Some(removed) = outcome.inspect_removed
                && view.inspect == Some(removed)
            {
                view.inspect = None;
            }
        }
        Ok(outcome)
    }

    /// 应用共享总仓调节。
    fn adjust_warehouse_inner(
        &mut self,
        region: RegionId,
        item: ItemId,
        set: Option<u64>,
        delta: Option<i64>,
    ) -> Result<u64, GameRuntimeError> {
        let edit = match (set, delta) {
            (None, None) => {
                return Err(GameRuntimeError::InvalidInput(
                    "请指定 set 或 delta 数量参数".to_string(),
                ));
            }
            (Some(_), Some(_)) => {
                return Err(GameRuntimeError::InvalidInput(
                    "set 与 delta 只能二选一".to_string(),
                ));
            }
            (Some(value), None) => value.min(self.warehouse_cap_for(region)?),
            (None, Some(delta)) => {
                let cap = self.warehouse_cap_for(region)?;
                let current = self.warehouse_value(region, item)?;
                if delta >= 0 {
                    current.saturating_add(delta as u64).min(cap)
                } else {
                    current.saturating_sub(delta.unsigned_abs())
                }
            }
        };
        let active = self
            .active
            .as_mut()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?;
        let runtime = active.regions.get_mut(&region).ok_or_else(|| {
            GameRuntimeError::InvalidInput(format!("当前存档不存在地区：{}", region.as_str()))
        })?;
        runtime.world.set_warehouse_count(item, edit);
        Ok(active.layout_rev)
    }

    /// 更新当前存档的物品收藏，返回按默认物品顺序排列的当前收藏列表。
    fn set_favorite_item_inner(
        &mut self,
        item: ItemId,
        favorite: bool,
    ) -> Result<Vec<ItemId>, GameRuntimeError> {
        let active = self
            .active
            .as_mut()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?;
        if favorite {
            active.favorite_items.insert(item);
        } else {
            active.favorite_items.remove(&item);
        }
        Ok(active.favorite_items.iter().copied().collect())
    }

    /// 读取某地区总仓单物品上限。
    fn warehouse_cap_for(&self, region: RegionId) -> Result<u64, GameRuntimeError> {
        let active = self
            .active
            .as_ref()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?;
        active
            .regions
            .get(&region)
            .map(|runtime| runtime.world.warehouse_cap())
            .ok_or_else(|| {
                GameRuntimeError::InvalidInput(format!("当前存档不存在地区：{}", region.as_str()))
            })
    }

    /// 读取某地区总仓当前库存。
    fn warehouse_value(&self, region: RegionId, item: ItemId) -> Result<u64, GameRuntimeError> {
        let active = self
            .active
            .as_ref()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?;
        active
            .regions
            .get(&region)
            .map(|runtime| runtime.world.warehouse()[item.index()])
            .ok_or_else(|| {
                GameRuntimeError::InvalidInput(format!("当前存档不存在地区：{}", region.as_str()))
            })
    }

    /// 汇总当前会话中指定地区的生产报表；省略地区时使用会话当前查看地区。
    fn production_report_inner(
        &self,
        region: Option<RegionId>,
    ) -> Result<ProductionReport, GameRuntimeError> {
        let active = self
            .active
            .as_ref()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?;
        let region = region.unwrap_or(active.last_region);
        let runtime = active.regions.get(&region).ok_or_else(|| {
            GameRuntimeError::InvalidInput(format!("当前存档不存在地区：{}", region.as_str()))
        })?;
        let recipe_cache = runtime.telemetry.theoretical_recipe_cache();
        Ok(build_production_report(
            &active.session_id,
            region,
            active.unified_tick,
            active.paused,
            &runtime.world,
            runtime.history.history(),
            &recipe_cache,
        ))
    }

    /// 向当前连接发送一条消息；发送失败时释放失效连接。
    fn send_message(&mut self, message: ServerMessage) {
        let failed = self
            .connection
            .as_ref()
            .is_some_and(|connection| connection.outbound.send(message).is_err());
        if failed {
            self.connection = None;
            self.view = None;
        }
    }

    /// 发送当前查看视角的最新动态帧。
    fn send_frame(&mut self) {
        let frame = match (&self.active, &self.view) {
            (Some(active), Some(view)) => active.project_frame_for(view),
            _ => return,
        };
        self.send_message(ServerMessage::Frame(Box::new(frame)));
    }

    /// 连接建立或切档后发送静态骨架与首帧。
    fn send_initial_state(&mut self) {
        let message = match &self.active {
            Some(active) => {
                if self.view.is_none() {
                    self.view = Some(active.default_view());
                }
                ServerMessage::Layout(Box::new(active.project_layout()))
            }
            None => ServerMessage::Idle,
        };
        self.send_message(message);
        if self.active.is_some() {
            self.send_frame();
        }
    }

    /// 执行当前连接的一条强类型控制消息。
    fn handle_ws_message(&mut self, conn_id: u64, message: ClientMessage) {
        if self
            .connection
            .as_ref()
            .is_none_or(|connection| connection.id != conn_id)
        {
            return;
        }
        match message {
            ClientMessage::Ping => self.send_message(ServerMessage::Pong),
            ClientMessage::Subscribe {
                req_id,
                region,
                zone,
                inspect,
            } => match self.resolve_subscription(region, zone.as_deref(), inspect) {
                Ok((view, layout_rev)) => {
                    self.view = Some(view);
                    if req_id.is_some() {
                        self.send_ack(req_id, Ok(layout_rev));
                    }
                    self.send_frame();
                }
                Err(err) => self.send_ack(req_id, Err(err.to_string())),
            },
            ClientMessage::Playback {
                req_id,
                paused,
                speed,
            } => {
                let result = self.set_playback_inner(paused, speed);
                let ok = result.is_ok();
                self.send_ack(req_id, result.map_err(|err| err.to_string()));
                if ok && self.active.is_some() {
                    self.send_frame();
                }
            }
            ClientMessage::Step { req_id, ticks } => {
                let result = self.step_ticks_inner(ticks);
                let ok = result.is_ok();
                self.send_ack(req_id, result.map_err(|err| err.to_string()));
                if ok && self.active.is_some() {
                    self.send_frame();
                }
            }
            ClientMessage::AdjustWarehouse {
                req_id,
                region,
                item,
                set,
                delta,
            } => {
                let target_region = region
                    .or_else(|| self.view.as_ref().map(|view| view.region))
                    .or_else(|| self.active.as_ref().map(|active| active.last_region));
                let result = match target_region {
                    Some(region) => self
                        .adjust_warehouse_inner(region, item, set, delta)
                        .map_err(|err| err.to_string()),
                    None => Err("当前未加载游戏存档".to_string()),
                };
                let ok = result.is_ok();
                self.send_ack(req_id, result);
                if ok {
                    self.send_frame();
                }
            }
            ClientMessage::SetFavoriteItem {
                req_id,
                item,
                favorite,
            } => {
                let layout_rev = self.active.as_ref().map_or(0, |active| active.layout_rev);
                match self.set_favorite_item_inner(item, favorite) {
                    Ok(items) => {
                        self.send_ack(req_id, Ok(layout_rev));
                        self.send_message(ServerMessage::FavoriteItems { items });
                    }
                    Err(err) => self.send_ack(req_id, Err(err.to_string())),
                }
            }
            ClientMessage::PlaceBuilding {
                req_id,
                region,
                zone,
                kind,
                pos,
                rot,
            } => self.handle_ws_edit(
                req_id,
                EditOperation::PlaceBuilding {
                    region,
                    zone,
                    kind,
                    pos,
                    rot,
                },
            ),
            ClientMessage::MoveBuilding {
                req_id,
                region,
                zone,
                pos,
                kind,
                new_pos,
                new_rot,
            } => self.handle_ws_edit(
                req_id,
                EditOperation::MoveBuilding {
                    region,
                    zone,
                    pos,
                    kind,
                    new_pos,
                    new_rot,
                },
            ),
            ClientMessage::DeleteBuilding {
                req_id,
                region,
                zone,
                pos,
                kind,
            } => self.handle_ws_edit(
                req_id,
                EditOperation::DeleteBuilding {
                    region,
                    zone,
                    pos,
                    kind,
                },
            ),
            ClientMessage::UpdateBuildingConfig {
                req_id,
                region,
                zone,
                pos,
                kind,
                patch,
            } => self.handle_ws_edit(
                req_id,
                EditOperation::UpdateBuildingConfig {
                    region,
                    zone,
                    pos,
                    kind,
                    patch,
                },
            ),
            ClientMessage::TransferDeviceItem {
                req_id,
                region,
                zone,
                pos,
                pool,
                op,
            } => self.handle_ws_edit(
                req_id,
                EditOperation::TransferDeviceItem {
                    region,
                    zone,
                    pos,
                    pool,
                    op,
                },
            ),
            ClientMessage::PlacePath {
                req_id,
                region,
                zone,
                channel,
                dir_in,
                dir_out,
                pts,
            } => self.handle_ws_edit(
                req_id,
                EditOperation::PlacePath {
                    region,
                    zone,
                    channel,
                    dir_in,
                    dir_out,
                    pts,
                },
            ),
            ClientMessage::DeletePathCell {
                req_id,
                region,
                zone,
                channel,
                cell,
            } => self.handle_ws_edit(
                req_id,
                EditOperation::DeletePathCell {
                    region,
                    zone,
                    channel,
                    cell,
                },
            ),
            ClientMessage::DeletePathSegment {
                req_id,
                region,
                zone,
                channel,
                cell,
            } => self.handle_ws_edit(
                req_id,
                EditOperation::DeletePathSegment {
                    region,
                    zone,
                    channel,
                    cell,
                },
            ),
            ClientMessage::SetConduitLink {
                req_id,
                region,
                zone,
                inlet_pos,
                outlet_pos,
            } => self.handle_ws_edit(
                req_id,
                EditOperation::SetConduitLink {
                    region,
                    zone,
                    inlet_pos,
                    outlet_pos,
                },
            ),
            ClientMessage::RemoveConduitLink {
                req_id,
                region,
                zone,
                pos,
            } => self.handle_ws_edit(
                req_id,
                EditOperation::RemoveConduitLink { region, zone, pos },
            ),
        }
    }

    /// 统一处理来自 WebSocket 的编辑命令：回执 → 可选增量布局推送 → 即时动态帧。
    fn handle_ws_edit(&mut self, req_id: Option<String>, op: EditOperation) {
        match self.apply_edit_inner(op) {
            Ok(outcome) => {
                self.send_ack(req_id, Ok(outcome.layout_rev));
                if let Some(update) = outcome.layout_update {
                    self.send_message(ServerMessage::LayoutUpdated(Box::new(update)));
                }
                self.send_frame();
            }
            Err(err) => self.send_ack(req_id, Err(err.to_string())),
        }
    }

    /// 向当前连接发送命令回执。
    fn send_ack(&mut self, req_id: Option<String>, result: Result<u64, String>) {
        let message = match result {
            Ok(layout_rev) => ServerMessage::Ack {
                req_id,
                ok: true,
                error: None,
                layout_rev: Some(layout_rev),
            },
            Err(error) => ServerMessage::Ack {
                req_id,
                ok: false,
                error: Some(error),
                layout_rev: None,
            },
        };
        self.send_message(message);
    }
}

/// 在阻塞线程池执行磁盘操作；调用期间状态所有者等待结果。
async fn in_blocking<T, F>(label: &str, task: F) -> Result<T, GameRuntimeError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, GameRuntimeError> + Send + 'static,
{
    tokio::task::spawn_blocking(task)
        .await
        .map_err(|err| GameRuntimeError::Storage(format!("{label}任务异常中断：{err}")))?
}

/// 等待一个可选截止时间；`None` 时永远不触发。
async fn wait_until(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => tokio::time::sleep_until(deadline).await,
        None => std::future::pending::<()>().await,
    }
}
