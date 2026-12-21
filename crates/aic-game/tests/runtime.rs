//! `aic-game` 领域集成测试：
//! 覆盖单文件快照原子提交、最新按时间取、整档 fail-closed、单一时钟所有权、
//! 119+1 拍历史相位跨档边界、同档加载最新幂等、连接身份校验、自动存档计时。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use aic_data::{CATALOG, ItemId, RegionId};
use aic_game::{
    AUTO_SAVE_INTERVAL_SECS, AUTO_SAVE_MAX_COUNT, CreateSaveParams, GameRuntime, GameRuntimeError,
    RegionHistory, SaveSeedMode, SaveSnapshotKind, SaveStore, SaveStoreError, ServerMessage,
    SnapshotDraft,
};
use aic_sim::RegionSave;
use tokio::sync::{mpsc, oneshot};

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
        favorite_items: BTreeSet::new(),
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
    let second = store
        .append_snapshot(&save_id, blank_draft(SaveSnapshotKind::Auto, 40))
        .expect("追加自动存档失败");

    let latest = store.load(&save_id, None).expect("默认读取最新存档失败");
    assert_eq!(
        latest.snapshot.id, second.snapshot.id,
        "最新按槽内单调提交序号取，不依赖墙钟"
    );
    assert_eq!(latest.snapshot.seq, 3);
    assert_eq!(latest.snapshot.tick, 40);

    // 最新一份也允许删除，读档时自然回到剩下的下一份（不是靠回退指针）。
    store
        .delete_snapshot(&save_id, &second.snapshot.id)
        .expect("应允许删除最新一份存档");
    let latest = store.load(&save_id, None).expect("删除最新后读取失败");
    assert_eq!(latest.snapshot.id, first.snapshot.id);

    let mut newest_auto_id = String::new();
    for i in 0..(AUTO_SAVE_MAX_COUNT + 4) {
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

/// 整档 fail-closed：单文件快照缺少任一地区、JSON 损坏或地区清单为空，
/// 都会使整个存档槽位标为损坏并拒绝加载，其他独立健康存档不受影响。
#[test]
fn whole_save_fail_closed_rejects_corrupt_snapshot_or_missing_region() {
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

    // 从较旧快照中删掉武陵历史（快照文件内缺少声明地区，仍应整档 fail-closed）
    let old_snapshot_path = dir
        .join("saves")
        .join(&save_id)
        .join("snapshots")
        .join(format!("{old_snap_id}.json"));
    let mut old_snapshot: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&old_snapshot_path).expect("读取旧快照失败"))
            .expect("解析旧快照失败");
    old_snapshot["histories"]
        .as_object_mut()
        .expect("histories 应为对象")
        .remove("wuling");
    fs::write(
        &old_snapshot_path,
        serde_json::to_string_pretty(&old_snapshot).unwrap(),
    )
    .expect("写回损坏的旧快照失败");

    let list = store.list().expect("扫描存档列表失败");
    let target_summary = list
        .iter()
        .find(|s| s.id == save_id)
        .expect("应列出受损存档");
    assert!(!target_summary.valid, "任一地区历史缺失时应整档判损坏");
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
        .join(format!("{}.json", target2.snapshot.id));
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
        .join(format!("{}.json", target3.snapshot.id));
    let mut snap_val: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&snap_json_path).unwrap()).unwrap();
    snap_val["meta"]["regions"] = serde_json::json!({});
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

    // 5. 版本字段缺失不得由反序列化默认值补齐，必须按损坏拒绝
    let target4 = store
        .create_save(
            "缺失版本档".to_string(),
            blank_draft(SaveSnapshotKind::Manual, 0),
        )
        .expect("创建目标存档 4 失败");
    let version_path = dir
        .join("saves")
        .join(&target4.slot.id)
        .join("snapshots")
        .join(format!("{}.json", target4.snapshot.id));
    let mut version_value: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&version_path).unwrap()).unwrap();
    version_value["meta"]
        .as_object_mut()
        .expect("meta 应为对象")
        .remove("version");
    fs::write(
        &version_path,
        serde_json::to_string_pretty(&version_value).unwrap(),
    )
    .unwrap();
    assert!(
        matches!(
            store.load(&target4.slot.id, None),
            Err(SaveStoreError::Storage(_))
        ),
        "快照缺失 version 时必须拒绝"
    );

    // 健康对照档始终可正常加载
    assert!(store.load(&healthy.slot.id, None).is_ok());
    let _ = fs::remove_dir_all(&dir);
}

/// 单一时钟所有权与 119+1 拍历史边界——各地区 SimWorld 保持自身物理拍号不被回写，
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

    let store = SaveStore::new(dir.join("saves"));
    let created = store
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
    runtime.step_ticks(1).await.expect("推进 1 拍失败");
    let captured = runtime.capture_state().await.expect("捕获状态失败");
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

    runtime.step_ticks(119).await.expect("推进 119 拍失败");
    assert_eq!(
        runtime
            .region_history(RegionId::ValleyIv)
            .await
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
    runtime.step_ticks(1).await.expect("推进第 120 拍失败");

    let hist = runtime
        .region_history(RegionId::ValleyIv)
        .await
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
    let store = SaveStore::new(dir.join("saves"));
    let a_saved = store
        .load(&save_a.slot.id, Some(&a_detail.snapshots[0].id))
        .expect("读取切档前存档失败");
    assert_eq!(
        a_saved.regions[&RegionId::ValleyIv].warehouse[&ItemId::OriginiumOre],
        500,
        "切档前保存应包含刚修改的仓库库存"
    );

    let current = runtime.snapshot().await.expect("应存在活跃会话 B");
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
    assert!(runtime.snapshot().await.is_some(), "删快照不应关闭活跃会话");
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
        .adjust_warehouse(RegionId::Wuling, ItemId::OriginiumOre, Some(123), None)
        .await
        .expect("调整 B 仓库失败");
    runtime
        .close_session()
        .await
        .expect("退出会话应先保存当前状态");
    assert!(runtime.snapshot().await.is_none());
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
        store.append_snapshot(&save_a.slot.id, blank_draft(SaveSnapshotKind::Auto, 9)),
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
    assert!(runtime.snapshot().await.is_some(), "自动存档不应关闭会话");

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
        .join("data/blueprints/builtin");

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

/// 同存档的“加载最新”是幂等操作，不会先把当前进度存成新快照再在旧快照间往返；
/// 显式指定历史快照才是回档式切档，仍会先保存当前进度。
#[tokio::test]
async fn load_latest_of_active_save_is_idempotent_but_explicit_snapshot_rolls_back() {
    let dir = temp_dir("reload-latest");
    let runtime = GameRuntime::new(dir.join("saves"));
    let created = runtime
        .create_save(CreateSaveParams {
            name: "同档重载测试".to_string(),
            active_region: RegionId::ValleyIv,
            default_seed: SaveSeedMode::Blank,
            per_region_seed: BTreeMap::new(),
            builtin_blueprints_dir: dir.join("blueprints/builtin"),
            load: true,
            paused: true,
        })
        .await
        .expect("创建并加载存档失败");
    let save_id = created.slot.id.clone();
    let initial_snapshot = created.snapshot.id.clone();
    let before = runtime.snapshot().await.expect("应存在活跃会话");

    runtime.step_ticks(3).await.expect("推进 3 拍失败");
    let advanced = runtime.snapshot().await.expect("应存在活跃会话");
    let reloaded = runtime
        .load_save(save_id.clone(), None, false)
        .await
        .expect("同档加载最新失败");
    assert_eq!(
        reloaded.session_id, advanced.session_id,
        "同档加载最新不应新建会话"
    );
    assert_eq!(reloaded.tick, advanced.tick, "同档加载最新不应回退当前进度");
    assert_eq!(reloaded.tick, before.tick + 3);
    let detail = runtime
        .get_save_detail(save_id.clone())
        .await
        .expect("读取存档详情失败");
    assert_eq!(
        detail.snapshots.len(),
        1,
        "同档加载最新不应偷偷追加“切换前保存”"
    );

    let rolled_back = runtime
        .load_save(save_id.clone(), Some(initial_snapshot), true)
        .await
        .expect("显式加载历史快照失败");
    assert_eq!(rolled_back.tick, 0, "显式指定历史快照应实际回档");
    assert_ne!(rolled_back.session_id, advanced.session_id);
    let detail = runtime
        .get_save_detail(save_id)
        .await
        .expect("读取回档后详情失败");
    assert_eq!(detail.snapshots.len(), 2, "显式回档切档前仍要保存当前进度");
    assert_eq!(detail.snapshots[0].label.as_deref(), Some("切换前保存"));

    runtime.close_session().await.expect("关闭会话失败");
    let _ = fs::remove_dir_all(&dir);
}

/// WebSocket 连接身份只在状态所有者内判定：被接管旧连接迟到的步进命令不得修改新连接会话。
#[tokio::test]
async fn superseded_ws_connection_commands_are_rejected() {
    let dir = temp_dir("ws-owner");
    let runtime = GameRuntime::new(dir.join("saves"));
    runtime
        .create_save(CreateSaveParams {
            name: "连接身份测试".to_string(),
            active_region: RegionId::ValleyIv,
            default_seed: SaveSeedMode::Blank,
            per_region_seed: BTreeMap::new(),
            builtin_blueprints_dir: dir.join("blueprints/builtin"),
            load: true,
            paused: true,
        })
        .await
        .expect("创建并加载存档失败");
    let initial_tick = runtime.snapshot().await.expect("应存在活跃会话").tick;

    let (out_a, mut rx_a) = mpsc::unbounded_channel();
    let (kick_a, kicked_a) = oneshot::channel();
    let conn_a = runtime
        .connect_ws(out_a, kick_a)
        .await
        .expect("连接 A 注册失败");
    let (out_b, _rx_b) = mpsc::unbounded_channel();
    let (kick_b, _kicked_b) = oneshot::channel();
    let conn_b = runtime
        .connect_ws(out_b, kick_b)
        .await
        .expect("连接 B 注册失败");
    assert!(kicked_a.await.is_ok(), "旧连接应收到接管通知");
    assert_ne!(conn_a, conn_b);
    while rx_a.try_recv().is_ok() {}

    runtime.receive_ws_text(
        conn_a,
        serde_json::json!({
            "type": "step",
            "req_id": "stale-step",
            "ticks": 5,
        })
        .to_string(),
    );
    let after_stale = runtime.snapshot().await.expect("应存在活跃会话");
    assert_eq!(after_stale.tick, initial_tick, "已接管连接的命令不得生效");

    runtime.receive_ws_text(
        conn_b,
        serde_json::json!({
            "type": "step",
            "req_id": "current-step",
            "ticks": 2,
        })
        .to_string(),
    );
    let after_current = runtime.snapshot().await.expect("应存在活跃会话");
    assert_eq!(after_current.tick, initial_tick + 2, "当前连接的命令应生效");

    runtime.close_session().await.expect("关闭会话失败");
    let _ = fs::remove_dir_all(&dir);
}

/// `set` 与 `delta` 同时提供时直接拒绝，不能静默忽略其中一个。
#[tokio::test]
async fn ambiguous_warehouse_edit_is_rejected_without_mutation() {
    let dir = temp_dir("warehouse-edit");
    let runtime = GameRuntime::new(dir.join("saves"));
    runtime
        .create_save(CreateSaveParams {
            name: "总仓参数校验".to_string(),
            active_region: RegionId::ValleyIv,
            default_seed: SaveSeedMode::Blank,
            per_region_seed: BTreeMap::new(),
            builtin_blueprints_dir: dir.join("blueprints/builtin"),
            load: true,
            paused: true,
        })
        .await
        .expect("创建并加载存档失败");
    let item = ItemId::OriginiumOre;
    let before = runtime.capture_state().await.expect("捕获状态失败").regions[&RegionId::ValleyIv]
        .warehouse
        .get(&item)
        .copied()
        .unwrap_or(0);

    let result = runtime
        .adjust_warehouse(RegionId::ValleyIv, item, Some(500), Some(1))
        .await;
    assert!(matches!(result, Err(GameRuntimeError::InvalidInput(_))));
    let after = runtime.capture_state().await.expect("捕获状态失败").regions[&RegionId::ValleyIv]
        .warehouse
        .get(&item)
        .copied()
        .unwrap_or(0);
    assert_eq!(after, before, "被拒绝的二义编辑不能改变总仓");

    runtime.close_session().await.expect("关闭会话失败");
    let _ = fs::remove_dir_all(&dir);
}

/// 收藏物品随存档快照保存、恢复和回档，不随会话切换丢失，也不泄漏到旧快照。
#[tokio::test]
async fn favorite_items_follow_snapshots_and_restore_with_reload() {
    let dir = temp_dir("favorite-items");
    let runtime = GameRuntime::new(dir.join("saves"));
    let created = runtime
        .create_save(CreateSaveParams {
            name: "收藏测试档".to_string(),
            active_region: RegionId::ValleyIv,
            default_seed: SaveSeedMode::Blank,
            per_region_seed: BTreeMap::new(),
            builtin_blueprints_dir: dir.join("blueprints/builtin"),
            load: true,
            paused: true,
        })
        .await
        .expect("创建并加载存档失败");
    assert!(
        created
            .session
            .as_ref()
            .expect("应立即返回会话")
            .favorite_items
            .is_empty()
    );

    let (out, mut rx) = mpsc::unbounded_channel();
    let (kick, _kicked) = oneshot::channel();
    let conn = runtime
        .connect_ws(out, kick)
        .await
        .expect("注册测试连接失败");
    while rx.try_recv().is_ok() {}

    async fn wait_favorites(rx: &mut mpsc::UnboundedReceiver<ServerMessage>) -> Vec<ItemId> {
        loop {
            match rx.recv().await {
                Some(ServerMessage::FavoriteItems { items }) => return items,
                Some(_) => {}
                None => panic!("收藏更新消息通道意外关闭"),
            }
        }
    }

    runtime.receive_ws_text(
        conn,
        serde_json::json!({
            "type": "set_favorite_item",
            "req_id": "fav-1",
            "item": "water_clean",
            "favorite": true,
        })
        .to_string(),
    );
    let favorites =
        tokio::time::timeout(std::time::Duration::from_secs(2), wait_favorites(&mut rx))
            .await
            .expect("收藏更新应返回消息");
    assert_eq!(favorites, vec![ItemId::WaterClean]);
    assert_eq!(
        runtime
            .snapshot()
            .await
            .expect("应存在活跃会话")
            .favorite_items,
        vec![ItemId::WaterClean]
    );

    let saved = runtime
        .save_active_session(Some("带收藏".to_string()))
        .await
        .expect("保存带收藏的会话失败");
    let rolled_back = runtime
        .load_save(
            created.slot.id.clone(),
            Some(created.snapshot.id.clone()),
            true,
        )
        .await
        .expect("回档到初始快照失败");
    assert!(
        rolled_back.favorite_items.is_empty(),
        "回档到初始快照不应带入后来新增的收藏"
    );
    let restored = runtime
        .load_save(created.slot.id.clone(), Some(saved.snapshot.id), true)
        .await
        .expect("加载带收藏的快照失败");
    assert_eq!(restored.favorite_items, vec![ItemId::WaterClean]);

    runtime.receive_ws_text(
        conn,
        serde_json::json!({
            "type": "set_favorite_item",
            "req_id": "fav-2",
            "item": "water_clean",
            "favorite": false,
        })
        .to_string(),
    );
    let cleared = tokio::time::timeout(std::time::Duration::from_secs(2), wait_favorites(&mut rx))
        .await
        .expect("取消收藏应返回消息");
    assert!(cleared.is_empty());

    runtime.close_session().await.expect("关闭会话失败");
    let _ = fs::remove_dir_all(&dir);
}

/// JSON 结构合法但基地布局存在阻塞错误时，存档列表与读档激活都不得放行。
#[tokio::test]
async fn blocking_layout_error_fails_both_save_list_and_load() {
    let dir = temp_dir("blocking-layout");
    let store = SaveStore::new(dir.join("saves"));
    let created = store
        .create_save(
            "布局损坏档".to_string(),
            blank_draft(SaveSnapshotKind::Manual, 0),
        )
        .expect("创建测试存档失败");
    let save_id = created.slot.id.clone();

    // 在四号谷地枢纽区塞入两台坐标完全重叠的精炼炉，保持 JSON 与版本合法，但制造静态阻塞布局错误。
    let snap_path = dir
        .join("saves")
        .join(&save_id)
        .join("snapshots")
        .join(format!("{}.json", created.snapshot.id));
    let mut doc: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&snap_path).expect("读取快照失败"))
            .expect("解析快照失败");
    let buildings = doc["regions"]["valley_iv"]["bases"]["hub"]["buildings"]
        .as_array_mut()
        .expect("buildings 应为数组");
    buildings.push(serde_json::json!({ "kind": "refining_unit", "pos": [0, 0], "rot": 0 }));
    buildings.push(serde_json::json!({ "kind": "refining_unit", "pos": [0, 0], "rot": 0 }));
    fs::write(&snap_path, serde_json::to_string_pretty(&doc).unwrap()).expect("写回篡改快照失败");

    let list = store.list().expect("读取存档列表失败");
    let summary = list
        .iter()
        .find(|item| item.id == save_id)
        .expect("列表应包含该损坏存档");
    assert!(
        !summary.valid,
        "含阻塞布局错误的存档在列表不应标记为 valid=true"
    );
    assert!(
        summary
            .error
            .as_deref()
            .is_some_and(|msg| msg.contains("阻塞布局错误")),
        "列表错误原因应指明阻塞布局错误：{:?}",
        summary.error
    );

    let runtime = GameRuntime::new(dir.join("saves"));
    assert!(
        matches!(
            runtime.load_save(save_id, None, true).await,
            Err(GameRuntimeError::Storage(_))
        ),
        "含阻塞布局错误的存档在读档激活时也必须被拒绝"
    );

    let _ = fs::remove_dir_all(&dir);
}

/// 墙钟回拨导致新快照 `created_at_ms` 更小时，最新选择与自动裁剪仍严格按单调 `seq` 保留新进度。
#[test]
fn clock_rollback_does_not_demote_or_prune_newest_snapshot() {
    let dir = temp_dir("clock-rollback");
    let store = SaveStore::new(dir.join("saves"));
    let created = store
        .create_save(
            "时钟回拨档".to_string(),
            blank_draft(SaveSnapshotKind::Manual, 0),
        )
        .expect("创建测试存档失败");
    let save_id = created.slot.id.clone();

    // 先写入恰好 AUTO_SAVE_MAX_COUNT 份自动快照，把它们的墙钟时间统一推向未来。
    let mut old_auto_ids = Vec::new();
    for i in 0..AUTO_SAVE_MAX_COUNT {
        let saved = store
            .append_snapshot(
                &save_id,
                blank_draft(SaveSnapshotKind::Auto, (i + 1) as u64),
            )
            .expect("追加自动存档失败");
        let path = dir
            .join("saves")
            .join(&save_id)
            .join("snapshots")
            .join(format!("{}.json", saved.snapshot.id));
        let mut doc: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        doc["meta"]["created_at_ms"] = serde_json::json!(9_999_999_999_000u64 + i as u64);
        fs::write(&path, serde_json::to_string_pretty(&doc).unwrap()).unwrap();
        old_auto_ids.push(saved.snapshot.id);
    }

    // 再追加一份最新自动快照（当前系统时间远小于上面伪造的未来时间，模拟时钟大幅回拨）。
    let newest = store
        .append_snapshot(&save_id, blank_draft(SaveSnapshotKind::Auto, 999))
        .expect("追加回拨后的最新自动存档失败");

    let loaded = store.load(&save_id, None).expect("加载最新存档失败");
    assert_eq!(
        loaded.snapshot.id, newest.snapshot.id,
        "即使墙钟大幅回拨，默认加载最新也必须选中提交序号最大的快照"
    );
    assert_eq!(loaded.snapshot.tick, 999);

    let detail = store.get_detail(&save_id).expect("读取存档详情失败");
    assert!(
        detail
            .snapshots
            .iter()
            .any(|snap| snap.id == newest.snapshot.id),
        "自动裁剪不得误删墙钟更早但提交序号最新的自动快照"
    );
    assert!(
        !detail
            .snapshots
            .iter()
            .any(|snap| snap.id == old_auto_ids[0]),
        "自动裁剪应淘汰提交序号最旧的自动快照"
    );

    let _ = fs::remove_dir_all(&dir);
}
