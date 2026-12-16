//! `aic-game` 领域集成测试：
//! 覆盖多存档原子提交、最新按时间取、整档 fail-closed、
//! 单一时钟所有权、119+1 拍历史相位跨档边界、生命周期事务等待与只读并发、自动存档计时。

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use aic_data::{CATALOG, ItemId, RegionId};
use aic_game::{
    AUTO_SAVE_INTERVAL_SECS, AUTO_SAVE_MAX_COUNT, CreateSaveParams, GameRuntime, GameRuntimeError,
    RegionHistory, SaveSeedMode, SaveSnapshotKind, SaveStore, SaveStoreError, SnapshotDraft,
};
use aic_sim::RegionSave;

static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let seq = TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "aic-game-test-{tag}-{}-{seq}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    ));
    fs::create_dir_all(&dir).expect("创建临时测试目录失败");
    dir
}

fn blank_draft(kind: SaveSnapshotKind, tick: u64) -> SnapshotDraft {
    let mut regions = BTreeMap::new();
    let mut histories = BTreeMap::new();
    let mut active_zones = BTreeMap::new();
    for rid in [RegionId::ValleyIv, RegionId::Wuling] {
        let save = RegionSave::new_blank_region(rid);
        let default_zone = save
            .ordered_bases()
            .expect("读取默认基地顺序失败")
            .first()
            .expect("地区至少含一座基地")
            .0
            .zone
            .to_string();
        active_zones.insert(rid, default_zone);
        regions.insert(rid, save);
        histories.insert(rid, RegionHistory::default());
    }
    SnapshotDraft {
        kind,
        label: Some(format!("tick-{tick}")),
        active_region: RegionId::ValleyIv,
        active_zones,
        regions,
        histories,
        tick,
    }
}

/// 最新一份存档完全由保存时间决定；“删除最新”和自动裁剪都不需要维护额外指针。
#[test]
fn latest_snapshot_is_derived_from_timestamp_and_auto_pruning_keeps_newest() {
    let dir = temp_dir("latest-derived");
    let store = SaveStore::new(dir.join("saves"));

    let created = store
        .create_save(
            "时间线测试档".to_string(),
            blank_draft(SaveSnapshotKind::Manual, 0),
        )
        .expect("创建初始存档失败");
    let save_id = created.slot.id.clone();
    assert!(save_id.starts_with("save_"), "存档槽标识应使用时间戳格式");

    let first = store
        .append_snapshot(&save_id, blank_draft(SaveSnapshotKind::Manual, 100))
        .expect("追加手动存档失败");
    std::thread::sleep(std::time::Duration::from_millis(2));
    let second = store
        .append_snapshot(&save_id, blank_draft(SaveSnapshotKind::Auto, 40))
        .expect("追加自动存档失败");

    let latest = store.load(&save_id, None).expect("默认读取最新存档失败");
    assert_eq!(
        latest.snapshot.id, second.snapshot.id,
        "最新按保存时间取，不看状态版本"
    );
    assert_eq!(latest.snapshot.tick, 40);

    // 最新一份也允许删除，读档时自然回到剩下的下一份（不是靠回退指针）。
    store
        .delete_snapshot(&save_id, &second.snapshot.id)
        .expect("应允许删除最新一份存档");
    let latest = store.load(&save_id, None).expect("删除最新后读取失败");
    assert_eq!(latest.snapshot.id, first.snapshot.id);

    let mut newest_auto_id = String::new();
    for i in 0..(AUTO_SAVE_MAX_COUNT + 4) {
        std::thread::sleep(std::time::Duration::from_millis(2));
        let saved = store
            .append_snapshot(&save_id, blank_draft(SaveSnapshotKind::Auto, i as u64 + 10))
            .expect("追加自动存档失败");
        newest_auto_id = saved.snapshot.id;
    }
    let detail = store.get_detail(&save_id).expect("读取详情失败");
    let auto_count = detail
        .snapshots
        .iter()
        .filter(|snapshot| snapshot.kind == SaveSnapshotKind::Auto)
        .count();
    assert_eq!(auto_count, AUTO_SAVE_MAX_COUNT, "自动存档按上限裁剪最旧");
    assert_eq!(
        detail
            .snapshots
            .first()
            .map(|snapshot| snapshot.id.as_str()),
        Some(newest_auto_id.as_str()),
        "最新一份自动存档不能被裁掉"
    );

    let _ = fs::remove_dir_all(&dir);
}

/// P1-1：整档 fail-closed 完整性边界——缺失整个 history 目录、单条历史快照损坏或空地区清单，
/// 均使整个存档槽位标为损坏并拒绝加载，但同目录下的其他独立健康存档不受影响。
#[test]
fn whole_save_fail_closed_rejects_missing_history_dir_and_any_corrupt_snapshot() {
    let dir = temp_dir("fail-closed");
    let store = SaveStore::new(dir.join("saves"));

    // 1. 创建一个始终保持健康的对照存档
    let healthy = store
        .create_save(
            "健康对照档".to_string(),
            blank_draft(SaveSnapshotKind::Manual, 0),
        )
        .expect("创建健康存档失败");

    // 2. 创建目标存档并追加第二份快照，随后破坏较旧的第一份快照
    let target = store
        .create_save(
            "受损存档".to_string(),
            blank_draft(SaveSnapshotKind::Manual, 0),
        )
        .expect("创建目标存档失败");
    let save_id = target.slot.id.clone();
    let old_snap_id = target.snapshot.id.clone();
    let newer = store
        .append_snapshot(&save_id, blank_draft(SaveSnapshotKind::Manual, 20))
        .expect("追加第二份快照失败");

    // 删除较旧快照的整个 history/ 目录（即便最新是较新快照，也应整档 fail-closed）
    let old_hist_dir = dir
        .join("saves")
        .join(&save_id)
        .join("snapshots")
        .join(&old_snap_id)
        .join("history");
    fs::remove_dir_all(&old_hist_dir).expect("删除旧快照 history 目录失败");

    let list = store.list().expect("扫描存档列表失败");
    let target_summary = list
        .iter()
        .find(|s| s.id == save_id)
        .expect("应列出受损存档");
    assert!(
        !target_summary.valid,
        "任一历史快照缺失 history/ 目录时应整档判损坏"
    );
    assert!(target_summary.error.is_some());

    let healthy_summary = list
        .iter()
        .find(|s| s.id == healthy.slot.id)
        .expect("应列出健康对照档");
    assert!(healthy_summary.valid, "其他独立健康存档不应受受损存档牵连");

    assert!(
        matches!(store.get_detail(&save_id), Err(SaveStoreError::Storage(_))),
        "get_detail 应对受损存档返回 Storage 错误"
    );
    assert!(
        matches!(
            store.load(&save_id, Some(&newer.snapshot.id)),
            Err(SaveStoreError::Storage(_))
        ),
        "整档 fail-closed 下即使指定较新快照也不得加载受损存档"
    );

    // 3. 损坏最新快照内的地区历史 JSON 内容
    let target2 = store
        .create_save(
            "历史 JSON 损坏档".to_string(),
            blank_draft(SaveSnapshotKind::Manual, 0),
        )
        .expect("创建目标存档 2 失败");
    let hist_file = dir
        .join("saves")
        .join(&target2.slot.id)
        .join("snapshots")
        .join(&target2.snapshot.id)
        .join("history/wuling.json");
    fs::write(&hist_file, "{ broken json").expect("写入损坏历史文件失败");
    assert!(
        matches!(
            store.load(&target2.slot.id, None),
            Err(SaveStoreError::Storage(_))
        ),
        "历史文件 JSON 损坏时 load 必须拒绝"
    );

    // 4. 空地区清单 snapshot.regions = {} 必须拒绝
    let target3 = store
        .create_save(
            "空清单档".to_string(),
            blank_draft(SaveSnapshotKind::Manual, 0),
        )
        .expect("创建目标存档 3 失败");
    let snap_json_path = dir
        .join("saves")
        .join(&target3.slot.id)
        .join("snapshots")
        .join(&target3.snapshot.id)
        .join("snapshot.json");
    let mut snap_val: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&snap_json_path).unwrap()).unwrap();
    snap_val["regions"] = serde_json::json!({});
    fs::write(
        &snap_json_path,
        serde_json::to_string_pretty(&snap_val).unwrap(),
    )
    .unwrap();
    assert!(
        matches!(
            store.load(&target3.slot.id, None),
            Err(SaveStoreError::Storage(_))
        ),
        "regions 清单为空的快照必须拒绝"
    );

    // 健康对照档始终可正常加载
    assert!(store.load(&healthy.slot.id, None).is_ok());
    let _ = fs::remove_dir_all(&dir);
}

/// P1-2：单一时钟所有权与 119+1 拍历史边界——各地区 SimWorld 保持自身物理拍号不被回写，
/// 会话统一时钟取自快照 `tick`；跨存读档在 119+1 拍边界准确结算首条 1 分钟历史桶。
#[tokio::test]
async fn single_clock_ownership_and_119_plus_1_history_phase_boundary() {
    let dir = temp_dir("clock-phase");
    let runtime = GameRuntime::new(dir.join("saves"));

    // 构造四号谷地物理拍号 100、武陵物理拍号 0，但会话快照统一拍号 100 的测试存档
    let mut draft = blank_draft(SaveSnapshotKind::Manual, 100);
    let mut valley_world = draft.regions[&RegionId::ValleyIv]
        .into_world(aic_sim::SimOptions::default())
        .expect("编译四号谷地失败");
    for _ in 0..100 {
        valley_world.step();
    }
    let valley_bases = draft.regions[&RegionId::ValleyIv].bases.clone();
    draft
        .regions
        .insert(RegionId::ValleyIv, valley_world.capture_save(valley_bases));

    let created = runtime
        .save_store()
        .create_save("时钟测试档".to_string(), draft)
        .expect("创建测试档失败");

    let snap = runtime
        .load_save(created.slot.id.clone(), None, true)
        .await
        .expect("加载存档失败");
    assert_eq!(
        snap.tick, 100,
        "会话统一拍号应沿用快照 tick=100，而非取地区最小值 0"
    );

    // 推进 1 拍后捕获，核对各地区自身物理时钟保持独立递增而未被重置
    runtime
        .session()
        .step_ticks(1)
        .await
        .expect("推进 1 拍失败");
    let captured = runtime.session().capture_state().expect("捕获状态失败");
    assert_eq!(captured.tick, 101);
    assert_eq!(
        captured.regions[&RegionId::ValleyIv]
            .runtime
            .as_ref()
            .map(|r| r.tick),
        Some(101),
        "四号谷地自身物理时钟应自然推进至 101"
    );
    assert_eq!(
        captured.regions[&RegionId::Wuling]
            .runtime
            .as_ref()
            .map(|r| r.tick),
        Some(1),
        "武陵自身物理时钟应自然推进至 1"
    );

    // 验证 119 + 1 拍跨存读档历史切桶边界
    let created2 = runtime
        .create_save(CreateSaveParams {
            name: "相位边界档".to_string(),
            active_region: RegionId::ValleyIv,
            default_seed: SaveSeedMode::Blank,
            per_region_seed: BTreeMap::new(),
            builtin_blueprints_dir: dir.join("blueprints/builtin"),
            load: true,
            paused: true,
        })
        .await
        .expect("建档并加载失败");

    runtime
        .session()
        .step_ticks(119)
        .await
        .expect("推进 119 拍失败");
    assert_eq!(
        runtime
            .session()
            .region_history(RegionId::ValleyIv)
            .expect("应存在历史")
            .buckets_1m
            .len(),
        0,
        "119 拍时不应提前结算 1 分钟桶"
    );

    // 保存并重加载，再推进 1 拍应恰好凑满 120 拍结算首桶
    runtime
        .save_active_session(Some("119拍节点".to_string()))
        .await
        .expect("保存 119 拍节点失败");
    runtime.close_session().await.expect("关闭会话失败");
    runtime
        .load_save(created2.slot.id, None, true)
        .await
        .expect("重加载 119 拍节点失败");
    runtime
        .session()
        .step_ticks(1)
        .await
        .expect("推进第 120 拍失败");

    let hist = runtime
        .session()
        .region_history(RegionId::ValleyIv)
        .expect("应存在历史");
    assert_eq!(
        hist.buckets_1m.len(),
        1,
        "119 + 1 拍应准确结算首个 1 分钟桶"
    );
    assert_eq!(hist.buckets_1m[0].end_tick, 120);
    assert_eq!(hist.ticks_since_sample, 0);

    let _ = fs::remove_dir_all(&dir);
}

/// 禁止删除活跃存档与唯一快照；切档前先保存当前会话，退出前保存，关闭后才可删除旧档。
#[tokio::test]
async fn lifecycle_guards_block_active_delete_and_switch_saves_first() {
    let dir = temp_dir("lifecycle");
    let runtime = GameRuntime::new(dir.join("saves"));

    let save_a = runtime
        .create_save(CreateSaveParams {
            name: "存档A".to_string(),
            active_region: RegionId::ValleyIv,
            default_seed: SaveSeedMode::Blank,
            per_region_seed: BTreeMap::new(),
            builtin_blueprints_dir: dir.join("blueprints/builtin"),
            load: true,
            paused: true,
        })
        .await
        .expect("创建并加载 A 失败");
    assert!(save_a.session.is_some(), "应立即返回会话 A");

    let save_b = runtime
        .create_save(CreateSaveParams {
            name: "存档B".to_string(),
            active_region: RegionId::Wuling,
            default_seed: SaveSeedMode::Blank,
            per_region_seed: BTreeMap::new(),
            builtin_blueprints_dir: dir.join("blueprints/builtin"),
            load: false,
            paused: true,
        })
        .await
        .expect("创建 B 失败");

    // 禁止删除当前活跃存档 A，也禁止删除 A 唯一的一份存档。
    assert!(matches!(
        runtime.delete_save(save_a.slot.id.clone()).await,
        Err(GameRuntimeError::InvalidInput(_))
    ));
    assert!(matches!(
        runtime
            .delete_snapshot(save_a.slot.id.clone(), save_a.snapshot.id.clone())
            .await,
        Err(GameRuntimeError::InvalidInput(_))
    ));

    // 修改 A 后切到 B：切档本身应先在 A 写入一份“切换前保存”。
    runtime
        .session()
        .adjust_warehouse(RegionId::ValleyIv, ItemId::OriginiumOre, Some(500), None)
        .await
        .expect("调整 A 仓库失败");
    assert_eq!(
        runtime
            .get_save_detail(save_a.slot.id.clone())
            .await
            .expect("读取 A 详情失败")
            .snapshots
            .len(),
        1
    );
    let sess_b = runtime
        .load_save(save_b.slot.id.clone(), None, true)
        .await
        .expect("加载 B 失败");
    let a_detail = runtime
        .get_save_detail(save_a.slot.id.clone())
        .await
        .expect("读取切档后的 A 详情失败");
    assert_eq!(a_detail.snapshots.len(), 2, "切档前必须保存 A");
    assert_eq!(
        a_detail.snapshots[0].label.as_deref(),
        Some("切换前保存"),
        "切档前保存应有一份新存档"
    );
    let a_saved = runtime
        .save_store()
        .load(&save_a.slot.id, Some(&a_detail.snapshots[0].id))
        .expect("读取切档前存档失败");
    assert_eq!(
        a_saved.regions[&RegionId::ValleyIv].warehouse[&ItemId::OriginiumOre],
        500,
        "切档前保存应包含刚修改的仓库库存"
    );

    let current = runtime.session().snapshot().expect("应存在活跃会话 B");
    assert_eq!(current.save_id.as_deref(), Some(save_b.slot.id.as_str()));
    assert_ne!(
        save_a.session.as_ref().unwrap().session_id,
        sess_b.session_id
    );

    // 活跃存档内除唯一一份保护外，任意历史/当前快照都可以删除。
    runtime
        .save_active_session(Some("临时保存".to_string()))
        .await
        .expect("再保存一份用于删除测试的快照");
    let active_detail = runtime
        .get_save_detail(save_b.slot.id.clone())
        .await
        .expect("读取活跃存档详情失败");
    assert_eq!(active_detail.snapshots.len(), 2);
    let removable_id = active_detail.snapshots[0].id.clone();
    runtime
        .delete_snapshot(save_b.slot.id.clone(), removable_id)
        .await
        .expect("活跃存档应允许删除其中一份快照");
    assert!(
        runtime.session().snapshot().is_some(),
        "删快照不应关闭活跃会话"
    );
    assert_eq!(
        runtime
            .get_save_detail(save_b.slot.id.clone())
            .await
            .expect("删除后读取详情失败")
            .snapshots
            .len(),
        1,
        "活跃存档只剩一份快照"
    );

    // 退出会话前必须保存；没有活跃会话时关闭是空操作。
    let b_before = runtime
        .get_save_detail(save_b.slot.id.clone())
        .await
        .expect("读取 B 详情失败")
        .snapshots
        .len();
    runtime
        .session()
        .adjust_warehouse(RegionId::Wuling, ItemId::OriginiumOre, Some(123), None)
        .await
        .expect("调整 B 仓库失败");
    runtime
        .close_session()
        .await
        .expect("退出会话应先保存当前状态");
    assert!(runtime.session().snapshot().is_none());
    let b_after = runtime
        .get_save_detail(save_b.slot.id.clone())
        .await
        .expect("读取退出后的 B 详情失败");
    assert_eq!(
        b_after.snapshots.len(),
        b_before + 1,
        "退出会话应多一份存档"
    );
    assert_eq!(b_after.snapshots[0].label.as_deref(), Some("退出前保存"));
    runtime
        .close_session()
        .await
        .expect("无活跃会话时关闭应成功");

    // 关闭会话后可正常删除 A；删除后追加返回 NotFound，绝不复活。
    runtime
        .delete_save(save_a.slot.id.clone())
        .await
        .expect("关闭会话后应允许删除 A");
    assert!(matches!(
        runtime
            .save_store()
            .append_snapshot(&save_a.slot.id, blank_draft(SaveSnapshotKind::Auto, 9)),
        Err(SaveStoreError::NotFound(_))
    ));

    let _ = fs::remove_dir_all(&dir);
}

/// 自动存档从会话加载开始按真实时间计时：暂停也计时，且不看是否有未保存状态。
#[tokio::test(start_paused = true)]
async fn auto_save_timer_uses_wall_time_while_paused() {
    let dir = temp_dir("autosave");
    let runtime = GameRuntime::new(dir.join("saves"));
    let created = runtime
        .create_save(CreateSaveParams {
            name: "自动存档测试档".to_string(),
            active_region: RegionId::ValleyIv,
            default_seed: SaveSeedMode::Blank,
            per_region_seed: BTreeMap::new(),
            builtin_blueprints_dir: dir.join("blueprints/builtin"),
            load: true,
            paused: true,
        })
        .await
        .expect("创建并加载自动存档测试档失败");
    let save_id = created.slot.id.clone();
    assert!(created.session.expect("应返回会话").paused);

    // 让刚创建的自动存档任务先执行到 sleep，确保它会注册在下面推进的 600 秒时间点上。
    tokio::task::yield_now().await;
    tokio::time::advance(std::time::Duration::from_secs(AUTO_SAVE_INTERVAL_SECS)).await;

    let mut snapshot_count = 0usize;
    for _ in 0..100 {
        tokio::task::spawn_blocking(|| std::thread::sleep(std::time::Duration::from_millis(10)))
            .await
            .expect("等待自动存档落盘失败");
        if let Ok(detail) = runtime.get_save_detail(save_id.clone()).await {
            snapshot_count = detail.snapshots.len();
            if snapshot_count > 1 {
                break;
            }
        }
    }
    assert_eq!(snapshot_count, 2, "暂停时到点也应自动追加一份存档");
    let detail = runtime
        .get_save_detail(save_id.clone())
        .await
        .expect("读取自动存档详情失败");
    assert_eq!(detail.snapshots[0].kind, SaveSnapshotKind::Auto);
    assert_eq!(detail.snapshots[0].label.as_deref(), Some("自动存档"));
    assert!(
        runtime.session().snapshot().is_some(),
        "自动存档不应关闭会话"
    );

    runtime.close_session().await.expect("关闭会话失败");
    let _ = fs::remove_dir_all(&dir);
}

/// 蓝图开局必须覆盖全部地区基地，并为每座基地保留恰好一台协议核心。
#[tokio::test]
async fn blueprint_seed_contains_every_base_with_one_protocol_core() {
    let dir = temp_dir("blueprint-seed");
    let runtime = GameRuntime::new(dir.join("saves"));
    let builtin_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("blueprints/builtin");

    let created = runtime
        .create_save(CreateSaveParams {
            name: "蓝图开局校验档".to_string(),
            active_region: RegionId::ValleyIv,
            default_seed: SaveSeedMode::Blueprint,
            per_region_seed: BTreeMap::new(),
            builtin_blueprints_dir: builtin_dir,
            load: true,
            paused: true,
        })
        .await
        .expect("完整蓝图开局应创建并加载成功");
    let session = created.session.expect("立即加载应返回会话快照");

    for region in [RegionId::ValleyIv, RegionId::Wuling] {
        let region_snapshot = session.regions.get(&region).expect("应包含全部地区");
        let bases = CATALOG.region(region).bases;
        assert_eq!(
            region_snapshot.bases.len(),
            bases.len(),
            "蓝图开局应包含地区全部工业基地"
        );
        for base in bases {
            let factory = region_snapshot
                .bases
                .get(base.zone)
                .expect("应包含每座基地的地图");
            assert_eq!(
                factory
                    .buildings
                    .iter()
                    .filter(|building| aic_blueprint::is_protocol_core(building.kind))
                    .count(),
                1,
                "{} 基地应恰好存在一台协议核心",
                base.zone
            );
        }
        assert!(
            region_snapshot
                .validations
                .iter()
                .all(aic_sim::ValidationReport::is_valid),
            "蓝图开局全部基地应通过静态校验"
        );
    }

    runtime.close_session().await.expect("关闭会话失败");
    let _ = fs::remove_dir_all(&dir);
}
