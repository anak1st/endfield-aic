//! 本地多存档读写器：槽位只是归类，下面每个时间戳目录是一份完整存档。
//!
//! 最新一份按保存时间取（时间戳倒序第一条）；整档完整性校验 fail-closed。

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::time::UNIX_EPOCH;

use aic_data::CATALOG;
use aic_sim::{RegionSave, TICKS_PER_SEC, atomic_write_string};
use serde::{Deserialize, Serialize};

use crate::history::{HISTORY_FORMAT_VERSION, RegionHistory};
use crate::saves::model::{
    AUTO_SAVE_MAX_COUNT, GAME_SAVE_FORMAT_VERSION, GameSaveDetail, GameSaveSummary, LoadedSnapshot,
    SaveSlotMeta, SaveSnapshotKind, SaveStoreError, SnapshotDraft, SnapshotMeta,
    SnapshotRegionSummary, current_unix_ms,
};

/// 同毫秒内生成唯一标识的递增序列号。
static ID_SEQ: AtomicU64 = AtomicU64::new(0);

/// 面向 `<data_dir>/saves/` 的本地多存档读写器。
///
/// 内部以读写锁保护文件访问：列表、详情与读档可并行，写盘独占；
/// 克隆共享同一把锁，调用方无需再额外串行化磁盘读写。
#[derive(Debug, Clone)]
pub struct SaveStore {
    /// 存档根目录路径。
    dir: PathBuf,
    /// 文件访问读写锁：多读并发或单写独占。
    io_lock: Arc<RwLock<()>>,
}

impl SaveStore {
    /// 绑定指定存档根目录。
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            io_lock: Arc::new(RwLock::new(())),
        }
    }

    /// 返回存档根目录路径。
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// 取得共享读锁，允许其它读取并行，但等待进行中的写盘结束。
    fn read_guard(&self) -> RwLockReadGuard<'_, ()> {
        self.io_lock.read().unwrap_or_else(|e| e.into_inner())
    }

    /// 取得独占写锁，等待所有读取与其它写入结束。
    fn write_guard(&self) -> RwLockWriteGuard<'_, ()> {
        self.io_lock.write().unwrap_or_else(|e| e.into_inner())
    }

    /// 校验存档或快照目录标识是否安全（仅允许 `1..=64` 位 ASCII 小写字母、数字、`-` 与 `_`）。
    pub fn is_valid_id(id: &str) -> bool {
        !id.is_empty()
            && id.len() <= 64
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
    }

    /// 生成唯一的整游存档槽标识（如 `save_1734231429000_0`）。
    pub fn generate_save_id(&self) -> String {
        let ts = current_unix_ms();
        let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed);
        format!("save_{ts}_{seq}")
    }

    /// 生成按时间戳排序的快照标识（如 `1734231429000_0_manual`）。
    pub fn generate_snapshot_id(&self, kind: SaveSnapshotKind) -> String {
        let ts = current_unix_ms();
        let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed);
        format!("{ts}_{seq}_{}", kind.as_str())
    }

    /// 返回第一层存档目录路径。
    fn save_dir(&self, save_id: &str) -> Result<PathBuf, SaveStoreError> {
        if !Self::is_valid_id(save_id) {
            return Err(SaveStoreError::InvalidInput(format!(
                "非法的存档标识：{save_id}"
            )));
        }
        Ok(self.dir.join(save_id))
    }

    /// 返回第二层快照目录路径。
    fn snapshot_dir(&self, save_id: &str, snapshot_id: &str) -> Result<PathBuf, SaveStoreError> {
        let root = self.save_dir(save_id)?;
        if !Self::is_valid_id(snapshot_id) {
            return Err(SaveStoreError::InvalidInput(format!(
                "非法的快照标识：{snapshot_id}"
            )));
        }
        Ok(root.join("snapshots").join(snapshot_id))
    }

    /// 扫描第一层全部游戏存档槽位（按最后更新时间倒序；单个存档损坏时整体标记 `valid = false`，不影响其余存档）。
    pub fn list(&self) -> Result<Vec<GameSaveSummary>, SaveStoreError> {
        let _read = self.read_guard();
        if !self.dir.exists() {
            return Ok(Vec::new());
        }
        let entries = fs::read_dir(&self.dir)
            .map_err(|err| SaveStoreError::Storage(format!("读取存档根目录失败：{err}")))?;

        let mut list = Vec::new();
        for entry in entries {
            let Ok(entry) = entry else {
                continue;
            };
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if name.starts_with('.') || !Self::is_valid_id(name) {
                continue;
            }

            match self.inspect_slot(name, &path) {
                Ok(summary) => list.push(summary),
                Err(reason) => {
                    let modified_ms = entry
                        .metadata()
                        .ok()
                        .and_then(|m| m.modified().ok())
                        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                        .map_or(0, |d| d.as_millis() as u64);
                    list.push(GameSaveSummary {
                        id: name.to_string(),
                        name: name.to_string(),
                        created_at_ms: modified_ms,
                        updated_at_ms: modified_ms,
                        snapshot_count: 0,
                        latest: None,
                        valid: false,
                        error: Some(reason),
                    });
                }
            }
        }

        list.sort_by(|a, b| {
            b.updated_at_ms
                .cmp(&a.updated_at_ms)
                .then_with(|| a.id.cmp(&b.id))
        });
        Ok(list)
    }

    /// 读取单个游戏存档槽位元信息及其全部第二层时间线快照列表（整档 fail-closed：任一快照损坏则整档报错）。
    pub fn get_detail(&self, save_id: &str) -> Result<GameSaveDetail, SaveStoreError> {
        let _read = self.read_guard();
        let dir = self.save_dir(save_id)?;
        if !dir.is_dir() {
            return Err(SaveStoreError::NotFound(format!("未找到存档：{save_id}")));
        }
        let (slot, snapshots) = self.read_verified_slot(save_id, &dir)?;
        Ok(GameSaveDetail { slot, snapshots })
    }

    /// 加载指定存档的最新快照（或指定 `snapshot_id` 的历史保存点）及其全部地区内容。
    ///
    /// 整档 fail-closed 规则：
    /// - 槽位内所有第二层快照元信息、地区清单及所声明文件路径必须完整有效；
    /// - 目标快照声明的每个地区必须同时存在并成功解析 `regions/<region>.json` 与 `history/<region>.json`。
    pub fn load(
        &self,
        save_id: &str,
        snapshot_id: Option<&str>,
    ) -> Result<LoadedSnapshot, SaveStoreError> {
        let _read = self.read_guard();
        let dir = self.save_dir(save_id)?;
        if !dir.is_dir() {
            return Err(SaveStoreError::NotFound(format!("未找到存档：{save_id}")));
        }
        let (slot, snapshots) = self.read_verified_slot(save_id, &dir)?;
        let target_id = snapshot_id
            .map(str::to_string)
            .or_else(|| snapshots.first().map(|snapshot| snapshot.id.clone()))
            .ok_or_else(|| SaveStoreError::Storage("存档不包含任何快照".to_string()))?;

        let snap_dir = self.snapshot_dir(save_id, &target_id)?;
        if !snap_dir.is_dir() {
            return Err(SaveStoreError::NotFound(format!(
                "未找到存档 {save_id} 的快照：{target_id}"
            )));
        }

        let mut snapshot = read_json::<SnapshotMeta>(&snap_dir.join("snapshot.json"))
            .map_err(SaveStoreError::Storage)?;
        validate_save_format_version(snapshot.version, "snapshot.json")?;
        snapshot.id = target_id;

        if snapshot.regions.is_empty() {
            return Err(SaveStoreError::Storage(
                "快照元数据缺少地区清单（regions），拒绝加载".to_string(),
            ));
        }

        let regions_dir = snap_dir.join("regions");
        let history_dir = snap_dir.join("history");
        let mut regions = BTreeMap::new();
        let mut histories = BTreeMap::new();

        for &region in snapshot.regions.keys() {
            let region_path = regions_dir.join(format!("{}.json", region.as_str()));
            if !region_path.is_file() {
                return Err(SaveStoreError::Storage(format!(
                    "快照缺失地区存档文件：regions/{}.json",
                    region.as_str()
                )));
            }
            let save = RegionSave::from_file(&region_path)
                .map_err(|err| SaveStoreError::Storage(format!("读取地区存档失败：{err}")))?;
            regions.insert(region, save);

            let history_path = history_dir.join(format!("{}.json", region.as_str()));
            if !history_path.is_file() {
                return Err(SaveStoreError::Storage(format!(
                    "快照缺失地区历史文件：history/{}.json",
                    region.as_str()
                )));
            }
            let parsed = read_json::<RegionHistory>(&history_path).map_err(|err| {
                SaveStoreError::Storage(format!(
                    "读取地区历史文件 history/{}.json 失败：{err}",
                    region.as_str()
                ))
            })?;
            if parsed.version == 0 || parsed.version > HISTORY_FORMAT_VERSION {
                return Err(SaveStoreError::Storage(format!(
                    "地区历史文件 history/{}.json 版本 {} 不受支持（支持 1..={HISTORY_FORMAT_VERSION}）",
                    region.as_str(),
                    parsed.version
                )));
            }
            histories.insert(region, parsed);
        }

        Ok(LoadedSnapshot {
            slot,
            snapshot,
            regions,
            histories,
        })
    }

    /// 创建全新的第一层存档槽位并写入首份第二层快照（含全部地区与初始历史）。
    pub fn create_save(
        &self,
        name: String,
        draft: SnapshotDraft,
    ) -> Result<LoadedSnapshot, SaveStoreError> {
        let _write = self.write_guard();
        let trimmed = name.trim().to_string();
        if trimmed.is_empty() {
            return Err(SaveStoreError::InvalidInput("存档名称不能为空".to_string()));
        }
        let save_id = self.generate_save_id();
        let now = current_unix_ms();
        let slot = SaveSlotMeta {
            version: GAME_SAVE_FORMAT_VERSION,
            id: save_id,
            name: trimmed,
            created_at_ms: now,
            updated_at_ms: now,
        };
        let dir = self.save_dir(&slot.id)?;
        match self.write_snapshot_inner(slot, draft) {
            Ok(loaded) => Ok(loaded),
            Err(err) => {
                let _ = fs::remove_dir_all(&dir);
                Err(err)
            }
        }
    }

    /// 在已有游戏存档槽位下追加一份新的时间线快照（支持手动保存与自动存档）。
    ///
    /// 目标槽位不存在时返回 `NotFound`，绝不重建空壳槽位。
    pub fn append_snapshot(
        &self,
        save_id: &str,
        draft: SnapshotDraft,
    ) -> Result<LoadedSnapshot, SaveStoreError> {
        let _write = self.write_guard();
        let dir = self.save_dir(save_id)?;
        let meta_path = dir.join("save.json");
        if !meta_path.is_file() {
            return Err(SaveStoreError::NotFound(format!(
                "目标存档不存在或已被删除：{save_id}"
            )));
        }
        let mut slot = read_json::<SaveSlotMeta>(&meta_path).map_err(SaveStoreError::Storage)?;
        validate_save_format_version(slot.version, "save.json")?;
        slot.id = save_id.to_string();

        self.write_snapshot_inner(slot, draft)
    }

    /// 重命名第一层游戏存档槽位。
    pub fn rename(&self, save_id: &str, new_name: &str) -> Result<SaveSlotMeta, SaveStoreError> {
        let _write = self.write_guard();
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            return Err(SaveStoreError::InvalidInput("存档名称不能为空".to_string()));
        }
        let dir = self.save_dir(save_id)?;
        let meta_path = dir.join("save.json");
        if !meta_path.is_file() {
            return Err(SaveStoreError::NotFound(format!("未找到存档：{save_id}")));
        }
        let mut slot = read_json::<SaveSlotMeta>(&meta_path).map_err(SaveStoreError::Storage)?;
        validate_save_format_version(slot.version, "save.json")?;
        slot.id = save_id.to_string();
        slot.name = trimmed.to_string();
        slot.updated_at_ms = current_unix_ms();
        write_json_atomic(&meta_path, &slot)?;
        Ok(slot)
    }

    /// 删除整个第一层存档目录（含全部历史快照，允许清理已损坏存档）。
    pub fn delete_save(&self, save_id: &str) -> Result<(), SaveStoreError> {
        let _write = self.write_guard();
        let dir = self.save_dir(save_id)?;
        if !dir.is_dir() {
            return Err(SaveStoreError::NotFound(format!("未找到存档：{save_id}")));
        }
        fs::remove_dir_all(&dir)
            .map_err(|err| SaveStoreError::Storage(format!("删除存档目录失败：{err}")))
    }

    /// 删除指定存档内的单条第二层快照（禁止删除唯一保留的快照）。最新快照读取时按时间戳推导。
    pub fn delete_snapshot(&self, save_id: &str, snapshot_id: &str) -> Result<(), SaveStoreError> {
        let _write = self.write_guard();
        let save_dir = self.save_dir(save_id)?;
        let snap_dir = self.snapshot_dir(save_id, snapshot_id)?;
        if !snap_dir.is_dir() {
            return Err(SaveStoreError::NotFound(format!(
                "未找到快照：{snapshot_id}"
            )));
        }
        let (_, existing) = self.read_verified_slot(save_id, &save_dir)?;
        if existing.len() <= 1 {
            return Err(SaveStoreError::InvalidInput(
                "不能删除存档内唯一保留的快照".to_string(),
            ));
        }

        fs::remove_dir_all(&snap_dir)
            .map_err(|err| SaveStoreError::Storage(format!("删除快照目录失败：{err}")))?;
        Ok(())
    }

    /// 核心原子写盘实现：先写入临时快照目录，再原子重命名入位。
    fn write_snapshot_inner(
        &self,
        mut slot: SaveSlotMeta,
        draft: SnapshotDraft,
    ) -> Result<LoadedSnapshot, SaveStoreError> {
        if draft.regions.is_empty() {
            return Err(SaveStoreError::InvalidInput(
                "快照草稿至少包含一个地区".to_string(),
            ));
        }
        let save_dir = self.save_dir(&slot.id)?;
        let snaps_root = save_dir.join("snapshots");
        fs::create_dir_all(&snaps_root)
            .map_err(|err| SaveStoreError::Storage(format!("创建快照目录失败：{err}")))?;

        let now = current_unix_ms();
        let snapshot_id = self.generate_snapshot_id(draft.kind);
        let region_summaries = draft
            .regions
            .iter()
            .map(|(&rid, save)| {
                let building_count = save.bases.values().map(|f| f.buildings.len()).sum();
                (
                    rid,
                    SnapshotRegionSummary {
                        region_name: CATALOG.region(rid).name.to_string(),
                        base_count: save.bases.len(),
                        building_count,
                        warehouse_item_kinds: save.warehouse.len(),
                    },
                )
            })
            .collect();

        let snapshot = SnapshotMeta {
            version: GAME_SAVE_FORMAT_VERSION,
            id: snapshot_id.clone(),
            kind: draft.kind,
            label: draft.label,
            created_at_ms: now,
            tick: draft.tick,
            world_secs: draft.tick / TICKS_PER_SEC,
            active_region: draft.active_region,
            active_zones: draft.active_zones,
            regions: region_summaries,
        };

        let tmp_dir = snaps_root.join(format!(
            ".{snapshot_id}.{}.{}.tmp",
            std::process::id(),
            ID_SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let final_dir = snaps_root.join(&snapshot_id);

        let write_result = (|| -> Result<(), SaveStoreError> {
            let reg_dir = tmp_dir.join("regions");
            let hist_dir = tmp_dir.join("history");
            fs::create_dir_all(&reg_dir)
                .map_err(|err| SaveStoreError::Storage(format!("创建临时地区目录失败：{err}")))?;
            fs::create_dir_all(&hist_dir)
                .map_err(|err| SaveStoreError::Storage(format!("创建临时历史目录失败：{err}")))?;

            write_json_atomic(&tmp_dir.join("snapshot.json"), &snapshot)?;
            for (&rid, save) in &draft.regions {
                let path = reg_dir.join(format!("{}.json", rid.as_str()));
                save.save_to_file(&path)
                    .map_err(|err| SaveStoreError::Storage(format!("写入地区存档失败：{err}")))?;
                let hist = draft.histories.get(&rid).cloned().unwrap_or_default();
                let hist_path = hist_dir.join(format!("{}.json", rid.as_str()));
                write_json_atomic(&hist_path, &hist)?;
            }
            Ok(())
        })();

        if let Err(err) = write_result {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err(err);
        }

        if let Err(err) = fs::rename(&tmp_dir, &final_dir) {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err(SaveStoreError::Storage(format!(
                "原子提交快照目录失败：{err}"
            )));
        }

        if draft.kind == SaveSnapshotKind::Auto {
            let _ = self.prune_auto_snapshots(&save_dir);
        }
        slot.updated_at_ms = now;
        write_json_atomic(&save_dir.join("save.json"), &slot)?;

        Ok(LoadedSnapshot {
            slot,
            snapshot,
            regions: draft.regions,
            histories: draft.histories,
        })
    }

    /// 整档校验并读取槽位元信息与全部第二层快照（任一文件缺失或损坏即整档失败）。
    fn read_verified_slot(
        &self,
        id: &str,
        dir: &Path,
    ) -> Result<(SaveSlotMeta, Vec<SnapshotMeta>), SaveStoreError> {
        let mut slot =
            read_json::<SaveSlotMeta>(&dir.join("save.json")).map_err(SaveStoreError::Storage)?;
        validate_save_format_version(slot.version, "save.json")?;
        slot.id = id.to_string();

        let snapshots = self.scan_snapshots_strict(dir)?;
        if snapshots.is_empty() {
            return Err(SaveStoreError::Storage(
                "存档目录内不包含任何快照".to_string(),
            ));
        }

        Ok((slot, snapshots))
    }

    /// 检查并构造单个第一层存档槽位的列表摘要（整档 fail-closed）。
    fn inspect_slot(&self, id: &str, dir: &Path) -> Result<GameSaveSummary, String> {
        let (slot, snapshots) = self
            .read_verified_slot(id, dir)
            .map_err(|err| err.to_string())?;
        let latest = snapshots.first().cloned();

        Ok(GameSaveSummary {
            id: slot.id,
            name: slot.name,
            created_at_ms: slot.created_at_ms,
            updated_at_ms: slot.updated_at_ms,
            snapshot_count: snapshots.len(),
            latest,
            valid: true,
            error: None,
        })
    }

    /// 严格扫描指定存档下所有第二层快照目录：任一快照元数据、地区清单或所声明的地区/历史文件异常即整档报错。
    fn scan_snapshots_strict(&self, save_dir: &Path) -> Result<Vec<SnapshotMeta>, SaveStoreError> {
        let snaps_dir = save_dir.join("snapshots");
        if !snaps_dir.is_dir() {
            return Ok(Vec::new());
        }
        let entries = fs::read_dir(&snaps_dir)
            .map_err(|err| SaveStoreError::Storage(format!("读取快照列表失败：{err}")))?;

        let mut list = Vec::new();
        for entry in entries {
            let entry = entry
                .map_err(|err| SaveStoreError::Storage(format!("扫描快照目录项失败：{err}")))?;
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if name.starts_with('.') || !Self::is_valid_id(name) {
                continue;
            }
            let mut meta = read_json::<SnapshotMeta>(&path.join("snapshot.json"))
                .map_err(|err| SaveStoreError::Storage(format!("快照 {name} 元数据损坏：{err}")))?;
            validate_save_format_version(meta.version, &format!("snapshots/{name}/snapshot.json"))?;
            if meta.regions.is_empty() {
                return Err(SaveStoreError::Storage(format!(
                    "快照 {name} 缺少地区清单（regions）"
                )));
            }

            let regions_dir = path.join("regions");
            let history_dir = path.join("history");
            for &region in meta.regions.keys() {
                let region_file = regions_dir.join(format!("{}.json", region.as_str()));
                if !region_file.is_file() {
                    return Err(SaveStoreError::Storage(format!(
                        "快照 {name} 缺失地区存档文件：regions/{}.json",
                        region.as_str()
                    )));
                }
                let history_file = history_dir.join(format!("{}.json", region.as_str()));
                if !history_file.is_file() {
                    return Err(SaveStoreError::Storage(format!(
                        "快照 {name} 缺失地区历史文件：history/{}.json",
                        region.as_str()
                    )));
                }
            }

            meta.id = name.to_string();
            list.push(meta);
        }

        list.sort_by(|a, b| {
            b.created_at_ms
                .cmp(&a.created_at_ms)
                .then_with(|| snapshot_sequence(&b.id).cmp(&snapshot_sequence(&a.id)))
                .then_with(|| b.id.cmp(&a.id))
        });
        Ok(list)
    }

    /// 清理超出 `AUTO_SAVE_MAX_COUNT` 的最旧自动存档（绝不删除手动保存，也不删除最新快照）。
    fn prune_auto_snapshots(&self, save_dir: &Path) -> Result<(), SaveStoreError> {
        let all = self.scan_snapshots_strict(save_dir)?;
        let latest_id = all.first().map(|snapshot| snapshot.id.as_str());
        let auto_list: Vec<&SnapshotMeta> = all
            .iter()
            .filter(|s| s.kind == SaveSnapshotKind::Auto)
            .collect();
        if auto_list.len() <= AUTO_SAVE_MAX_COUNT {
            return Ok(());
        }
        for stale in &auto_list[AUTO_SAVE_MAX_COUNT..] {
            if latest_id == Some(stale.id.as_str()) {
                continue;
            }
            let dir = save_dir.join("snapshots").join(&stale.id);
            let _ = fs::remove_dir_all(dir);
        }
        Ok(())
    }
}

/// 从 `<unix_ms>_<序号>_<kind>` 形式的快照标识中取序号，用于同毫秒记录的稳定排序。
fn snapshot_sequence(snapshot_id: &str) -> u64 {
    snapshot_id
        .split('_')
        .nth(1)
        .and_then(|part| part.parse().ok())
        .unwrap_or(0)
}

/// 校验存档槽位或快照元数据版本号等于当前格式版本；旧格式一律按损坏处理。
fn validate_save_format_version(version: u32, file_label: &str) -> Result<(), SaveStoreError> {
    if version != GAME_SAVE_FORMAT_VERSION {
        return Err(SaveStoreError::Storage(format!(
            "{file_label} 版本 {version} 不是当前格式版本 {GAME_SAVE_FORMAT_VERSION}"
        )));
    }
    Ok(())
}

/// 从磁盘路径读取并反序列化 JSON 文档。
fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    let raw = fs::read_to_string(path).map_err(|err| format!("读取文件失败：{err}"))?;
    serde_json::from_str(&raw).map_err(|err| format!("JSON 格式解析失败：{err}"))
}

/// 将任意可序列化对象以原子替换方式写入磁盘 JSON 文件。
fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), SaveStoreError> {
    let content = serde_json::to_string_pretty(value)
        .map_err(|err| SaveStoreError::Storage(format!("序列化 JSON 失败：{err}")))?;
    atomic_write_string(path, &content)
        .map_err(|err| SaveStoreError::Storage(format!("写入文件失败：{err}")))
}
