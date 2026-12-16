//! 单人实时全游戏会话管理器与后台 2Hz 同步驱动循环。
//!
//! 关键不变量：
//! - 同一时刻至多存在一个活跃游戏会话与一条活跃连接（新连接自动接管并通知旧连接退出）；
//! - 各地区的物理世界、共享总仓、电网、配额与三档生产历史完全独立，各区 `SimWorld` 保持自身物理拍号不被回写；
//! - `unified_tick` 作为会话级统一时钟，由快照恢复并随每拍推进单调递增；
//! - 会改变会话或存档的操作在可等待的生命周期事务上串行执行，事务期间暂停推进 tick；只读列表/详情由 `SaveStore` 读写锁支持并发。

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use aic_data::{CATALOG, ItemId, RegionId};
use aic_sim::{BaseFactory, RegionSave, SimOptions, SimWorld, TICKS_PER_SEC, ValidationReport};
use tokio::sync::{Mutex as AsyncMutex, Notify, OwnedMutexGuard, broadcast, oneshot};

use crate::history::{HistoryTracker, RegionHistory};
use crate::saves::{
    AUTO_SAVE_INTERVAL_SECS, LoadedSnapshot, SaveSnapshotKind, SaveStore, SnapshotDraft,
};
use crate::session::projection::{FrameHeader, project_device_detail, project_sim_frame};
use crate::session::protocol::{
    SessionRegionSnapshot, SessionSignal, SessionSnapshot, SimFrame, ViewSubscription,
};

/// 实时会话允许的最大单次手动快进拍数（10 分钟 = 1200 拍，防止长时间持锁）。
pub const MAX_MANUAL_STEP_TICKS: u32 = 1200;

/// 会话实例递增序号。
static SESSION_SEQ: AtomicU64 = AtomicU64::new(0);
/// 活跃连接接管递增代次。
static WS_CONN_SEQ: AtomicU64 = AtomicU64::new(0);

/// 一次存档生命周期事务的独占守卫。
///
/// 并发的保存、读档、切档、关闭等请求在异步互斥锁上排队等待；
/// 持有期间暂停 tick 驱动推进，释放时唤醒；自动存档仅尝试占用而不排队。
pub(crate) struct ArchiveTransactionGuard {
    /// 生命周期互斥锁守卫；保证同一时刻只有一个事务。
    _lifecycle: OwnedMutexGuard<()>,
    /// 事务期间为真的 tick 暂停标记。
    tick_paused: Arc<AtomicBool>,
    /// 唤醒 tick 驱动的通知句柄。
    wakeup: Arc<Notify>,
}

impl ArchiveTransactionGuard {
    /// 由已取得的生命周期互斥守卫构造事务守卫，并暂停 tick 驱动。
    fn new(lock: OwnedMutexGuard<()>, tick_paused: Arc<AtomicBool>, wakeup: Arc<Notify>) -> Self {
        tick_paused.store(true, Ordering::Release);
        wakeup.notify_one();
        Self {
            _lifecycle: lock,
            tick_paused,
            wakeup,
        }
    }

    /// 立即尝试取得生命周期事务；已有事务进行时返回 `None`。
    fn try_acquire(
        lock: &Arc<AsyncMutex<()>>,
        tick_paused: Arc<AtomicBool>,
        wakeup: Arc<Notify>,
    ) -> Option<Self> {
        let guard = Arc::clone(lock).try_lock_owned().ok()?;
        Some(Self::new(guard, tick_paused, wakeup))
    }
}

impl Drop for ArchiveTransactionGuard {
    fn drop(&mut self) {
        self.tick_paused.store(false, Ordering::Release);
        self.wakeup.notify_one();
    }
}

/// 允许的播放倍速档位。
pub fn is_valid_speed(speed: u8) -> bool {
    matches!(speed, 1 | 2 | 4)
}

/// 根据倍速计算相邻两拍的推进间隔（1× 为 500ms，即 2Hz）。
fn tick_interval_for_speed(speed: u8) -> Duration {
    match speed {
        2 => Duration::from_millis(250),
        4 => Duration::from_millis(125),
        _ => Duration::from_millis(500),
    }
}

/// 单个地区在运行期会话中的独立运行态容器。
struct RegionRuntime {
    /// 所属地区标识。
    region: RegionId,
    /// 最近一次记录的默认基地 `zone`（用于初始落点与存档恢复）。
    last_zone: String,
    /// 该地区内有序基地 `zone` 列表。
    ordered_zones: Vec<String>,
    /// 该地区各基地静态实体布局。
    bases: BTreeMap<String, BaseFactory>,
    /// 与 `ordered_zones` 对应的静态校验报告缓存。
    validations: Vec<ValidationReport>,
    /// 该地区独立的离散仿真世界（独立维护自身物理拍号）。
    world: SimWorld,
    /// 该地区独立的多级生产历史采样器。
    history: HistoryTracker,
}

impl RegionRuntime {
    /// 投影供前端初始化与切区展示使用的地区静态快照。
    fn to_region_snapshot(&self) -> SessionRegionSnapshot {
        SessionRegionSnapshot {
            region: self.region,
            region_name: CATALOG.region(self.region).name,
            default_zone: self.last_zone.clone(),
            ordered_zones: self.ordered_zones.clone(),
            bases: self.bases.clone(),
            validations: self.validations.clone(),
        }
    }
}

/// 在拍点快速捕获的完整整游状态副本。
#[derive(Debug, Clone)]
pub struct CapturedSessionState {
    /// 捕获时刻的会话实例标识。
    pub session_id: String,
    /// 关联的本地第一层存档标识。
    pub save_id: Option<String>,
    /// 关联存档的展示名称。
    pub save_name: String,
    /// 捕获时刻的全游戏统一会话拍号。
    pub tick: u64,
    /// 捕获时刻正在查看的默认地区。
    pub active_region: RegionId,
    /// 捕获时刻各地区各自上次查看的基地 `zone`。
    pub active_zones: BTreeMap<RegionId, String>,
    /// 捕获时刻各地区的独立 `RegionSave`（含完整物理运行态快照）。
    pub regions: BTreeMap<RegionId, RegionSave>,
    /// 捕获时刻各地区的独立三档生产历史。
    pub histories: BTreeMap<RegionId, RegionHistory>,
}

impl CapturedSessionState {
    /// 转换为持久化存储层使用的结构化写入草稿。
    pub fn into_draft(self, kind: SaveSnapshotKind, label: Option<String>) -> SnapshotDraft {
        SnapshotDraft {
            kind,
            label,
            active_region: self.active_region,
            active_zones: self.active_zones,
            regions: self.regions,
            histories: self.histories,
            tick: self.tick,
        }
    }
}

/// 当前正在运行的一局整游活跃会话。
struct ActiveSession {
    /// 本次加载生成的唯一会话标识。
    session_id: String,
    /// 关联的第一层本地存档槽位标识。
    save_id: Option<String>,
    /// 存档展示名称。
    save_name: String,
    /// 静态布局版本号（加载或未来建拆编辑后递增）。
    layout_rev: u64,
    /// 当前是否暂停。
    paused: bool,
    /// 当前倍速（`1` / `2` / `4`）。
    speed: u8,
    /// 全游戏统一会话拍号（由存档快照恢复，每推进一拍递增 1）。
    unified_tick: u64,
    /// 当前查看的默认地区（随视角切换更新，用于存档与重连恢复）。
    last_region: RegionId,
    /// 全游戏各地区独立运行态表。
    regions: BTreeMap<RegionId, RegionRuntime>,
}

impl ActiveSession {
    /// 返回用于连接建立或存档恢复的默认视角订阅。
    fn default_view(&self) -> ViewSubscription {
        let rt = self
            .regions
            .get(&self.last_region)
            .or_else(|| self.regions.values().next())
            .expect("活跃游戏会话至少包含一个地区");
        ViewSubscription {
            region: rt.region,
            zone: rt.last_zone.clone(),
            inspect: None,
        }
    }

    /// 同步推进全游戏全部独立地区 1 拍，更新统一会话时钟、各区生产历史桶与权威修改版本。
    ///
    /// 每个地区的 `SimWorld` 保持自身物理时钟自然递增，不被外部时钟强行改写。
    fn step_all_regions_once(&mut self) {
        self.unified_tick += 1;
        for runtime in self.regions.values_mut() {
            runtime.world.step();
            runtime.history.on_tick(&runtime.world, self.unified_tick);
        }
    }

    /// 按指定视角订阅投影 2Hz 动态帧（若订阅目标已失效则自动回退默认视角）。
    fn project_frame_for(&self, sub: &ViewSubscription) -> SimFrame {
        let rt = self
            .regions
            .get(&sub.region)
            .or_else(|| self.regions.get(&self.last_region))
            .or_else(|| self.regions.values().next())
            .expect("活跃游戏会话至少包含一个地区");
        let zone = if rt.ordered_zones.iter().any(|z| z == &sub.zone) {
            sub.zone.as_str()
        } else {
            rt.last_zone.as_str()
        };
        let inspected_detail = sub
            .inspect
            .and_then(|pos| project_device_detail(&rt.world, rt.region, zone, pos));

        project_sim_frame(
            &rt.world,
            FrameHeader {
                session_id: &self.session_id,
                unified_tick: self.unified_tick,
                layout_rev: self.layout_rev,
                paused: self.paused,
                speed: self.speed,
                active_zone: zone,
            },
            inspected_detail,
        )
    }

    /// 投影供前端加载与布局刷新使用的全游戏静态骨架。
    fn project_snapshot(&self) -> SessionSnapshot {
        let default = self.default_view();
        let regions = self
            .regions
            .iter()
            .map(|(&rid, rt)| (rid, rt.to_region_snapshot()))
            .collect();
        SessionSnapshot {
            session_id: self.session_id.clone(),
            save_id: self.save_id.clone(),
            save_name: self.save_name.clone(),
            layout_rev: self.layout_rev,
            default_region: default.region,
            default_zone: default.zone,
            paused: self.paused,
            speed: self.speed,
            tick: self.unified_tick,
            world_secs: self.unified_tick / TICKS_PER_SEC,
            regions,
        }
    }

    /// 捕获当前整游状态副本（保留各地区自身 `world.tick`，会话统一拍号记录在 `tick` 字段）。
    fn capture_state(&self) -> CapturedSessionState {
        let mut active_zones = BTreeMap::new();
        let mut regions = BTreeMap::new();
        let mut histories = BTreeMap::new();

        for (&rid, rt) in &self.regions {
            active_zones.insert(rid, rt.last_zone.clone());
            let region_save = rt.world.capture_save(rt.bases.clone());
            regions.insert(rid, region_save);
            histories.insert(rid, rt.history.history().clone());
        }

        CapturedSessionState {
            session_id: self.session_id.clone(),
            save_id: self.save_id.clone(),
            save_name: self.save_name.clone(),
            tick: self.unified_tick,
            active_region: self.last_region,
            active_zones,
            regions,
            histories,
        }
    }
}

/// 持有当前活跃会话、唯一活跃连接句柄与驱动循环生命周期标志的共享宿主。
struct SessionHost {
    /// 当前活跃会话（未加载游戏时为 `None`）。
    active: Option<ActiveSession>,
    /// 后台 2Hz 驱动任务是否已启动。
    driver_started: bool,
    /// 宿主是否正在销毁，供后台驱动任务优雅退出。
    shutdown: bool,
    /// 当前唯一活跃连接的代次与接管通知发送端（新连接接入时通知旧连接关闭）。
    active_ws: Option<(u64, oneshot::Sender<()>)>,
}

/// 单人实时全游戏会话管理器。
pub struct GameSessionManager {
    /// 受互斥锁保护的活跃会话宿主。
    host: Arc<Mutex<SessionHost>>,
    /// 关联的本地多存档存储（自动存档计时器落盘）。
    save_store: SaveStore,
    /// 轻量化内部事件信号广播发送端。
    signals: broadcast::Sender<SessionSignal>,
    /// 唤醒后台 2Hz 驱动循环的通知句柄。
    wakeup: Arc<Notify>,
    /// 串行化存档生命周期事务的异步互斥锁；并发请求排队等待而不是被拒绝。
    lifecycle_lock: Arc<AsyncMutex<()>>,
    /// 生命周期事务进行期间暂停 tick 驱动推进。
    tick_paused: Arc<AtomicBool>,
}

impl std::fmt::Debug for GameSessionManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GameSessionManager").finish_non_exhaustive()
    }
}

impl GameSessionManager {
    /// 创建绑定指定多存档目录的空闲游戏会话管理器。
    pub fn new(save_store: SaveStore) -> Self {
        let (signals, _) = broadcast::channel(128);
        Self {
            host: Arc::new(Mutex::new(SessionHost {
                active: None,
                driver_started: false,
                shutdown: false,
                active_ws: None,
            })),
            save_store,
            signals,
            wakeup: Arc::new(Notify::new()),
            lifecycle_lock: Arc::new(AsyncMutex::new(())),
            tick_paused: Arc::new(AtomicBool::new(false)),
        }
    }

    /// 取得存档生命周期事务守卫；已有事务时异步等待而不是立即失败。
    pub(crate) async fn begin_archive_transaction(&self) -> ArchiveTransactionGuard {
        let guard = Arc::clone(&self.lifecycle_lock).lock_owned().await;
        ArchiveTransactionGuard::new(
            guard,
            Arc::clone(&self.tick_paused),
            Arc::clone(&self.wakeup),
        )
    }

    /// 注册当前唯一的活跃实时连接，并通知上一条旧连接优雅退出（单人单连接模型）。
    pub fn register_ws_connection(&self) -> (u64, oneshot::Receiver<()>) {
        let conn_id = WS_CONN_SEQ.fetch_add(1, Ordering::Relaxed) + 1;
        let (tx, rx) = oneshot::channel();
        let previous = {
            let mut guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
            guard.active_ws.replace((conn_id, tx))
        };
        if let Some((_, old_tx)) = previous {
            let _ = old_tx.send(());
        }
        (conn_id, rx)
    }

    /// 注销指定代次的连接（仅当仍是当前活跃连接时清理，防止旧连接误清接管后的新连接）。
    pub fn unregister_ws_connection(&self, conn_id: u64) {
        let mut guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
        if guard
            .active_ws
            .as_ref()
            .is_some_and(|(id, _)| *id == conn_id)
        {
            guard.active_ws = None;
        }
    }

    /// 判断指定第一层存档槽位是否正被当前活跃游戏会话使用。
    pub fn is_active_save(&self, save_id: &str) -> bool {
        let guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
        guard
            .active
            .as_ref()
            .is_some_and(|active| active.save_id.as_deref() == Some(save_id))
    }

    /// 订阅服务端内部广播的拍点、重载、自动存档与关闭信号。
    pub fn subscribe_signals(&self) -> broadcast::Receiver<SessionSignal> {
        self.signals.subscribe()
    }

    /// 确保存在于 Tokio 运行时中的后台 2Hz 驱动任务已启动（幂等懒启动）。
    fn ensure_driver_started(&self) {
        let should_spawn = {
            let mut guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
            if guard.driver_started || guard.shutdown {
                false
            } else {
                guard.driver_started = true;
                true
            }
        };
        if !should_spawn {
            return;
        }
        let Ok(handle) = tokio::runtime::Handle::try_current() else {
            let mut guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
            guard.driver_started = false;
            return;
        };
        let weak_host = Arc::downgrade(&self.host);
        let signals = self.signals.clone();
        let wakeup = Arc::clone(&self.wakeup);
        let tick_paused = Arc::clone(&self.tick_paused);
        handle.spawn(run_tick_driver(weak_host, signals, wakeup, tick_paused));
    }

    /// 为当前会话启动真实时间自动存档计时器：会话不关闭就一直计时，暂停和倍速不影响。
    fn schedule_auto_save_timer(&self, session_id: String) {
        let Ok(handle) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let weak_host = Arc::downgrade(&self.host);
        let save_store = self.save_store.clone();
        let signals = self.signals.clone();
        let lifecycle_lock = Arc::clone(&self.lifecycle_lock);
        let tick_paused = Arc::clone(&self.tick_paused);
        let wakeup = Arc::clone(&self.wakeup);
        handle.spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(AUTO_SAVE_INTERVAL_SECS)).await;
                let Some(host) = weak_host.upgrade() else {
                    break;
                };
                let same_session = {
                    let guard = host.lock().unwrap_or_else(|e| e.into_inner());
                    guard
                        .active
                        .as_ref()
                        .is_some_and(|active| active.session_id == session_id)
                };
                if !same_session {
                    break;
                }
                drop(host);

                // 有生命周期事务正在进行时跳过本轮，不排队等待。
                let Some(_transaction) = ArchiveTransactionGuard::try_acquire(
                    &lifecycle_lock,
                    Arc::clone(&tick_paused),
                    Arc::clone(&wakeup),
                ) else {
                    continue;
                };
                let Some(host) = weak_host.upgrade() else {
                    break;
                };
                let captured = {
                    let guard = host.lock().unwrap_or_else(|e| e.into_inner());
                    guard
                        .active
                        .as_ref()
                        .filter(|active| active.session_id == session_id)
                        .map(ActiveSession::capture_state)
                };
                drop(host);
                let Some(captured) = captured else {
                    continue;
                };
                let Some(save_id) = captured.save_id.clone() else {
                    continue;
                };
                let draft =
                    captured.into_draft(SaveSnapshotKind::Auto, Some("自动存档".to_string()));
                let store = save_store.clone();
                let save_id_for_append = save_id.clone();
                let result = tokio::task::spawn_blocking(move || {
                    store.append_snapshot(&save_id_for_append, draft)
                })
                .await;
                match result {
                    Ok(Ok(loaded)) => {
                        let _ = signals.send(SessionSignal::AutoSaved {
                            save_id,
                            snapshot_id: loaded.snapshot.id,
                            tick: loaded.snapshot.tick,
                        });
                    }
                    Ok(Err(err)) => tracing::warn!(save_id, "后台自动存档失败：{err:?}"),
                    Err(err) => tracing::warn!(save_id, "后台自动存档任务异常中断：{err}"),
                }
            }
        });
    }

    /// 从存档包编译全部地区，沿用存档记录的统一会话时钟并激活实时游戏会话。
    ///
    /// 各地区 `SimWorld` 保持自身恢复后的物理拍号，仅会话级 `unified_tick` 取自 `loaded.snapshot.tick`。
    pub fn load_from_snapshot(
        &self,
        mut loaded: LoadedSnapshot,
        start_paused: bool,
    ) -> Result<SessionSnapshot, String> {
        for region_def in CATALOG.regions() {
            loaded
                .regions
                .entry(region_def.id)
                .or_insert_with(|| RegionSave::new_blank_region(region_def.id));
            loaded.histories.entry(region_def.id).or_default();
        }

        let mut compiled_regions = BTreeMap::new();

        for (region, region_save) in loaded.regions {
            let validations = region_save.validate().map_err(|err| {
                format!("地区 {} 静态校验失败：{err}", CATALOG.region(region).name)
            })?;
            let ordered_zones: Vec<String> = validations.iter().map(|v| v.zone.clone()).collect();
            if ordered_zones.is_empty() {
                return Err(format!(
                    "地区 {} 不包含任何工业基地",
                    CATALOG.region(region).name
                ));
            }

            let options = SimOptions {
                stop_on_blackout: false,
                ..SimOptions::default()
            };
            let world = region_save.into_world(options).map_err(|err| {
                format!("地区 {} 编译恢复失败：{err}", CATALOG.region(region).name)
            })?;

            let last_zone = loaded
                .snapshot
                .active_zones
                .get(&region)
                .filter(|z| ordered_zones.iter().any(|oz| oz == *z))
                .cloned()
                .unwrap_or_else(|| ordered_zones[0].clone());

            let history = loaded.histories.remove(&region).unwrap_or_default();
            let tracker = HistoryTracker::new(history, &world);

            compiled_regions.insert(
                region,
                RegionRuntime {
                    region,
                    last_zone,
                    ordered_zones,
                    bases: region_save.bases,
                    validations,
                    world,
                    history: tracker,
                },
            );
        }

        let unified_tick = loaded.snapshot.tick;

        let last_region = if compiled_regions.contains_key(&loaded.snapshot.active_region) {
            loaded.snapshot.active_region
        } else {
            *compiled_regions.keys().next().expect("至少存在一个地区")
        };

        let session_id = format!(
            "sess-{}-{}",
            crate::saves::current_unix_ms(),
            SESSION_SEQ.fetch_add(1, Ordering::Relaxed)
        );

        let active = ActiveSession {
            session_id: session_id.clone(),
            save_id: Some(loaded.slot.id),
            save_name: loaded.slot.name,
            layout_rev: 1,
            paused: start_paused,
            speed: 1,
            unified_tick,
            last_region,
            regions: compiled_regions,
        };
        let snapshot = active.project_snapshot();

        {
            let mut guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
            guard.active = Some(active);
        }

        self.ensure_driver_started();
        self.schedule_auto_save_timer(session_id.clone());
        self.wakeup.notify_one();
        let _ = self.signals.send(SessionSignal::SnapshotChanged {
            session_id,
            layout_rev: 1,
            session_replaced: true,
        });
        Ok(snapshot)
    }

    /// 获取当前活跃会话的静态骨架（无活跃会话时返回 `None`）。
    pub fn snapshot(&self) -> Option<SessionSnapshot> {
        let guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
        guard.active.as_ref().map(ActiveSession::project_snapshot)
    }

    /// 当前是否有活跃游戏会话。
    pub fn has_active_session(&self) -> bool {
        let guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
        guard.active.is_some()
    }

    /// 获取当前活跃会话的默认视角订阅（供新连入的连接初始化视角）。
    pub fn default_view(&self) -> Option<ViewSubscription> {
        let guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
        guard.active.as_ref().map(ActiveSession::default_view)
    }

    /// 按当前视角订阅投影专属 `SimFrame`。
    pub fn project_frame(&self, sub: &ViewSubscription) -> Option<SimFrame> {
        let guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
        guard
            .active
            .as_ref()
            .map(|active| active.project_frame_for(sub))
    }

    /// 校验并更新当前观看视角订阅，同时记录最近地区/基地供下次存档恢复。
    pub fn resolve_subscription(
        &self,
        region: RegionId,
        zone: Option<&str>,
        inspect: Option<[u16; 2]>,
    ) -> Result<(ViewSubscription, u64), String> {
        let mut guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
        let active = guard
            .active
            .as_mut()
            .ok_or_else(|| "当前未加载游戏存档".to_string())?;
        let target = active
            .regions
            .get_mut(&region)
            .ok_or_else(|| format!("当前存档不存在地区：{}", region.as_str()))?;
        let resolved_zone = match zone {
            Some(z) => {
                if !target.ordered_zones.iter().any(|oz| oz == z) {
                    return Err(format!(
                        "地区 {} 不存在基地：{z}",
                        CATALOG.region(region).name
                    ));
                }
                z.to_string()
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

    /// 调整全局暂停状态或播放倍速（`1` / `2` / `4`），并广播刷新信号。
    pub fn set_playback(&self, paused: Option<bool>, speed: Option<u8>) -> Result<u64, String> {
        if let Some(s) = speed
            && !is_valid_speed(s)
        {
            return Err(format!("不支持的倍速值 {s}，仅支持 1 / 2 / 4"));
        }

        let (layout_rev, tick) = {
            let mut guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
            let active = guard
                .active
                .as_mut()
                .ok_or_else(|| "当前未加载游戏存档".to_string())?;
            if let Some(p) = paused {
                active.paused = p;
            }
            if let Some(s) = speed {
                active.speed = s;
            }
            (active.layout_rev, active.unified_tick)
        };

        self.ensure_driver_started();
        self.wakeup.notify_one();
        let _ = self.signals.send(SessionSignal::Tick { tick });
        Ok(layout_rev)
    }

    /// 手动同步推进全游戏全部地区指定拍数，并广播最新拍点信号。
    pub async fn step_ticks(&self, ticks: u32) -> Result<u64, String> {
        if ticks == 0 || ticks > MAX_MANUAL_STEP_TICKS {
            return Err(format!(
                "单次步进拍数必须在 1..={MAX_MANUAL_STEP_TICKS} 之间"
            ));
        }
        let _transaction = self.begin_archive_transaction().await;

        let (layout_rev, tick) = {
            let mut guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
            let active = guard
                .active
                .as_mut()
                .ok_or_else(|| "当前未加载游戏存档".to_string())?;
            for _ in 0..ticks {
                active.step_all_regions_once();
            }
            (active.layout_rev, active.unified_tick)
        };

        let _ = self.signals.send(SessionSignal::Tick { tick });
        Ok(layout_rev)
    }

    /// 手动向指定地区共享总仓放入、扣减或设置任意启动材料数量，并广播刷新信号。
    pub async fn adjust_warehouse(
        &self,
        region: RegionId,
        item: ItemId,
        set: Option<u64>,
        delta: Option<i64>,
    ) -> Result<u64, String> {
        if set.is_none() && delta.is_none() {
            return Err("请指定 set 或 delta 数量参数".to_string());
        }
        let _transaction = self.begin_archive_transaction().await;
        let (layout_rev, tick) = {
            let mut guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
            let active = guard
                .active
                .as_mut()
                .ok_or_else(|| "当前未加载游戏存档".to_string())?;
            let rt = active
                .regions
                .get_mut(&region)
                .ok_or_else(|| format!("当前存档不存在地区：{}", region.as_str()))?;
            let cap = rt.world.warehouse_cap();
            let cur = rt.world.warehouse()[item.index()];
            let next = if let Some(val) = set {
                val.min(cap)
            } else {
                let d = delta.unwrap_or(0);
                if d >= 0 {
                    cur.saturating_add(d as u64).min(cap)
                } else {
                    cur.saturating_sub(d.unsigned_abs())
                }
            };
            rt.world.set_warehouse_count(item, next);
            (active.layout_rev, active.unified_tick)
        };

        let _ = self.signals.send(SessionSignal::Tick { tick });
        Ok(layout_rev)
    }

    /// 获取指定地区当前内存中的完整三档生产历史数据（供报表接口或测试查询）。
    pub fn region_history(&self, region: RegionId) -> Option<RegionHistory> {
        let guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
        let active = guard.active.as_ref()?;
        active
            .regions
            .get(&region)
            .map(|rt| rt.history.history().clone())
    }

    /// 在拍点快速捕获当前整游状态副本（供外部阻塞线程池落盘，绝不在锁内做文件 IO）。
    pub fn capture_state(&self) -> Result<CapturedSessionState, String> {
        let guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
        let active = guard
            .active
            .as_ref()
            .ok_or_else(|| "当前未加载游戏存档".to_string())?;
        Ok(active.capture_state())
    }

    /// 同步重命名后的存档展示名称。
    pub fn sync_save_name(&self, save_id: &str, new_name: &str) {
        let mut guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(active) = guard.active.as_mut()
            && active.save_id.as_deref() == Some(save_id)
        {
            active.save_name = new_name.to_string();
        }
    }

    /// 卸载当前游戏会话并通知活跃连接回到空闲态。
    pub fn close(&self) {
        {
            let mut guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
            guard.active = None;
        }
        self.wakeup.notify_one();
        let _ = self.signals.send(SessionSignal::Closed);
    }
}

impl Drop for GameSessionManager {
    fn drop(&mut self) {
        {
            let mut guard = self.host.lock().unwrap_or_else(|e| e.into_inner());
            guard.shutdown = true;
        }
        self.wakeup.notify_one();
    }
}

/// 后台 2Hz 固定步长同步驱动协程：生命周期事务期间暂停推进，其余时间按暂停与倍速推进全部地区。
async fn run_tick_driver(
    weak_host: Weak<Mutex<SessionHost>>,
    signals: broadcast::Sender<SessionSignal>,
    wakeup: Arc<Notify>,
    tick_paused: Arc<AtomicBool>,
) {
    loop {
        let Some(host) = weak_host.upgrade() else {
            break;
        };

        let next_wait = {
            let guard = host.lock().unwrap_or_else(|e| e.into_inner());
            if guard.shutdown {
                break;
            }
            if tick_paused.load(Ordering::Acquire) {
                None
            } else {
                match &guard.active {
                    Some(active) if !active.paused => Some(tick_interval_for_speed(active.speed)),
                    _ => None,
                }
            }
        };

        let Some(interval) = next_wait else {
            drop(host);
            wakeup.notified().await;
            continue;
        };

        drop(host);
        tokio::select! {
            _ = tokio::time::sleep(interval) => {}
            _ = wakeup.notified() => continue,
        }

        let Some(host) = weak_host.upgrade() else {
            break;
        };
        let tick_opt = {
            let mut guard = host.lock().unwrap_or_else(|e| e.into_inner());
            if guard.shutdown {
                break;
            }
            if tick_paused.load(Ordering::Acquire) {
                None
            } else {
                match guard.active.as_mut() {
                    Some(active) if !active.paused => {
                        active.step_all_regions_once();
                        Some(active.unified_tick)
                    }
                    _ => None,
                }
            }
        };

        if let Some(tick) = tick_opt {
            let _ = signals.send(SessionSignal::Tick { tick });
        }
    }
}
