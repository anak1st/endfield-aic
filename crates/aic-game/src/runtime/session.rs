//! 活跃游戏会话的内存聚合状态（各地区物理世界、历史采样器、观测层与帧投影）。

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};

use aic_data::{CATALOG, ItemId, RegionId};
use aic_sim::{BaseFactory, SimOptions, SimWorld, TICKS_PER_SEC, ValidationReport};

use crate::history::HistoryTracker;
use crate::runtime::{CapturedSessionState, GameRuntimeError};
use crate::saves::LoadedSnapshot;
use crate::session::projection::{FrameHeader, project_inspected_detail, project_sim_frame};
use crate::session::protocol::{SessionLayout, SessionRegionLayout, SimFrame, ViewSubscription};
use crate::session::telemetry::SessionTelemetry;

/// 会话实例递增序号。
static SESSION_SEQ: AtomicU64 = AtomicU64::new(0);

/// 单个地区在会话内的运行态容器。
pub(crate) struct RegionRuntime {
    /// 所在地区。
    pub region: RegionId,
    /// 最近查看的基地。
    pub last_zone: String,
    /// 地区内有序基地列表。
    pub ordered_zones: Vec<String>,
    /// 各基地静态布局。
    pub bases: BTreeMap<String, BaseFactory>,
    /// 各基地静态校验结果。
    pub validations: Vec<ValidationReport>,
    /// 独立物理世界。
    pub world: SimWorld,
    /// 独立生产历史采样器。
    pub history: HistoryTracker,
    /// 会话级统一观测层（去抖状态、近期配方缓存与实时激活消耗速率，不入存档）。
    pub telemetry: SessionTelemetry,
}

impl RegionRuntime {
    /// 投影为前端初始化使用的地区静态摘要。
    fn to_region_layout(&self) -> SessionRegionLayout {
        SessionRegionLayout {
            region: self.region,
            region_name: CATALOG.region(self.region).name,
            default_zone: self.last_zone.clone(),
            ordered_zones: self.ordered_zones.clone(),
            bases: self.bases.clone(),
            validations: self.validations.clone(),
        }
    }
}

/// 一局正在运行的整游会话。
pub(crate) struct ActiveSession {
    /// 本次加载生成的会话标识。
    pub session_id: String,
    /// 所属存档槽标识。
    pub save_id: Option<String>,
    /// 所属存档名称。
    pub save_name: String,
    /// 静态布局版本号。
    pub layout_rev: u64,
    /// 是否暂停。
    pub paused: bool,
    /// 当前倍速。
    pub speed: u8,
    /// 全游戏统一拍号。
    pub unified_tick: u64,
    /// 当前查看的默认地区。
    pub last_region: RegionId,
    /// 各地区独立运行态。
    pub regions: BTreeMap<RegionId, RegionRuntime>,
    /// 当前存档收藏的物品。
    pub favorite_items: BTreeSet<ItemId>,
}

impl ActiveSession {
    /// 返回连接建立或存档恢复时使用的默认视角。
    pub fn default_view(&self) -> ViewSubscription {
        let runtime = self
            .regions
            .get(&self.last_region)
            .or_else(|| self.regions.values().next())
            .expect("活跃游戏会话至少包含一个地区");
        ViewSubscription {
            region: runtime.region,
            zone: runtime.last_zone.clone(),
            inspect: None,
        }
    }

    /// 同步推进所有地区 1 拍并累计历史。
    pub fn step_all_regions_once(&mut self) {
        self.unified_tick += 1;
        for runtime in self.regions.values_mut() {
            runtime.world.step();
            runtime.history.on_tick(&runtime.world, self.unified_tick);
            runtime.telemetry.observe(&runtime.world);
        }
    }

    /// 按指定视角投影动态帧。
    pub fn project_frame_for(&self, view: &ViewSubscription) -> SimFrame {
        let runtime = self
            .regions
            .get(&view.region)
            .or_else(|| self.regions.get(&self.last_region))
            .or_else(|| self.regions.values().next())
            .expect("活跃游戏会话至少包含一个地区");
        let zone = if runtime.ordered_zones.iter().any(|zone| zone == &view.zone) {
            view.zone.as_str()
        } else {
            runtime.last_zone.as_str()
        };
        let inspected_detail = view.inspect.and_then(|pos| {
            project_inspected_detail(
                &runtime.world,
                &runtime.telemetry,
                runtime.region,
                zone,
                pos,
            )
        });
        project_sim_frame(
            &runtime.world,
            &runtime.telemetry,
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

    /// 投影静态布局骨架。
    pub fn project_layout(&self) -> SessionLayout {
        let default = self.default_view();
        let regions = self
            .regions
            .iter()
            .map(|(&region, runtime)| (region, runtime.to_region_layout()))
            .collect();
        SessionLayout {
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
            favorite_items: self.favorite_items.iter().copied().collect(),
        }
    }

    /// 捕获当前整游状态。
    pub fn capture_state(&self) -> CapturedSessionState {
        let mut active_zones = BTreeMap::new();
        let mut regions = BTreeMap::new();
        let mut histories = BTreeMap::new();
        for (&region, runtime) in &self.regions {
            active_zones.insert(region, runtime.last_zone.clone());
            regions.insert(region, runtime.world.capture_save(runtime.bases.clone()));
            histories.insert(region, runtime.history.history().clone());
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
            favorite_items: self.favorite_items.clone(),
        }
    }
}

/// 由已加载的存档构建活跃会话；所有缺失或无效字段都直接拒绝。
pub(crate) fn build_active_session(
    mut loaded: LoadedSnapshot,
    paused: bool,
) -> Result<ActiveSession, GameRuntimeError> {
    let mut compiled_regions = BTreeMap::new();
    for region_def in CATALOG.regions() {
        let region = region_def.id;
        let region_save = loaded.regions.remove(&region).ok_or_else(|| {
            GameRuntimeError::Storage(format!("存档缺少地区：{}", region.as_str()))
        })?;
        let history = loaded.histories.remove(&region).ok_or_else(|| {
            GameRuntimeError::Storage(format!("存档缺少地区历史：{}", region.as_str()))
        })?;
        let validations = crate::saves::store::validate_region_save_blocking(region, &region_save)
            .map_err(GameRuntimeError::Storage)?;
        let ordered_zones: Vec<String> = validations.iter().map(|item| item.zone.clone()).collect();
        let options = SimOptions {
            stop_on_blackout: false,
            ..SimOptions::default()
        };
        let world = region_save.into_world(options).map_err(|err| {
            GameRuntimeError::Storage(format!(
                "地区 {} 编译恢复失败：{err}",
                CATALOG.region(region).name
            ))
        })?;
        let last_zone = loaded
            .snapshot
            .active_zones
            .get(&region)
            .filter(|zone| ordered_zones.iter().any(|item| item == *zone))
            .cloned()
            .ok_or_else(|| {
                GameRuntimeError::Storage(format!(
                    "存档中地区 {} 的默认基地无效",
                    CATALOG.region(region).name
                ))
            })?;
        let history = HistoryTracker::new(history, &world);
        let telemetry = SessionTelemetry::new(&world);
        compiled_regions.insert(
            region,
            RegionRuntime {
                region,
                last_zone,
                ordered_zones,
                bases: region_save.bases,
                validations,
                world,
                history,
                telemetry,
            },
        );
    }
    if !loaded.regions.is_empty() || !loaded.histories.is_empty() {
        return Err(GameRuntimeError::Storage("存档包含未知地区".to_string()));
    }

    let last_region = loaded.snapshot.active_region;
    if !compiled_regions.contains_key(&last_region) {
        return Err(GameRuntimeError::Storage(
            "存档的 active_region 无效".to_string(),
        ));
    }
    let session_id = format!(
        "sess_{}_{}",
        crate::saves::current_unix_ms(),
        SESSION_SEQ.fetch_add(1, Ordering::Relaxed)
    );
    Ok(ActiveSession {
        session_id,
        save_id: Some(loaded.slot.id),
        save_name: loaded.slot.name,
        layout_rev: 1,
        paused,
        speed: 1,
        unified_tick: loaded.snapshot.tick,
        last_region,
        regions: compiled_regions,
        favorite_items: loaded.favorite_items,
    })
}
