//! 本地多存档读写器：槽位只负责归类与展示名，每份快照是一个不可变 JSON 文件。
//!
//! 目录结构：
//! - `<save_id>/save.json`：槽位展示名与创建信息；
//! - `<save_id>/snapshots/<snapshot_id>.json`：元信息、全部地区存档与历史的完整快照。
//!
//! 快照文件一次原子替换写入；追加快照不修改槽位元信息，最新一份与自动裁剪均按槽内单调序号 `seq` 决定。
//! 列表与追加仅解析各快照的轻量头部并校验整档完整性，实际读档时再对目标快照执行完整反序列化与静态布局校验。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::UNIX_EPOCH;

use aic_data::{CATALOG, ItemId, RegionId};
use aic_sim::{
    RegionSave, SAVE_FORMAT_VERSION, TICKS_PER_SEC, ValidationReport, atomic_write_string,
};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use crate::file_id::is_valid_file_id;
use crate::history::{HISTORY_FORMAT_VERSION, RegionHistory};
use crate::saves::model::{
    AUTO_SAVE_MAX_COUNT, GAME_SAVE_FORMAT_VERSION, GameSaveDetail, GameSaveSummary, LoadedSnapshot,
    SaveSlotMeta, SaveSnapshotKind, SaveStoreError, SnapshotDraft, SnapshotMeta,
    SnapshotRegionSummary, current_unix_ms,
};

/// 同毫秒内生成唯一标识的递增序列号。
static ID_SEQ: AtomicU64 = AtomicU64::new(0);

/// 单份快照的完整落盘文档。
#[derive(Debug, Clone, Serialize, Deserialize)]
struct SnapshotFile {
    /// 保存在文件内的展示与索引元信息。
    meta: SnapshotMeta,
    /// 各地区完整的静态布局、仓库与运行态。
    regions: BTreeMap<RegionId, RegionSave>,
    /// 各地区独立的生产历史。
    histories: BTreeMap<RegionId, RegionHistory>,
    /// 玩家在当前存档中收藏的物品。
    #[serde(default)]
    favorite_items: BTreeSet<ItemId>,
}

/// 地区存档头部骨架（跳过基地实体与运行态明细，用于列表扫描与完整性校验）。
#[derive(Debug, Deserialize)]
struct RegionSaveHeader {
    version: u32,
    region: RegionId,
    bases: BTreeMap<String, IgnoredAny>,
}

/// 地区历史头部骨架（跳过历史桶数组明细）。
#[derive(Debug, Deserialize)]
struct RegionHistoryHeader {
    version: u32,
}

/// 快照轻量头部文档：验证完整 JSON 语法、版本与地区/历史清单一致性，无需分配重型实体数组。
#[derive(Debug, Deserialize)]
struct SnapshotHeaderFile {
    meta: SnapshotMeta,
    regions: BTreeMap<RegionId, RegionSaveHeader>,
    histories: BTreeMap<RegionId, RegionHistoryHeader>,
    #[serde(default)]
    favorite_items: IgnoredAny,
}

/// 面向 `<data_dir>/saves/` 的本地多存档读写器。
///
/// 该类型只保存目录路径，不在内部加锁；同一目录的并发访问由上层单一状态所有者串行化。
#[derive(Debug, Clone)]
pub struct SaveStore {
    /// 存档根目录路径。
    dir: PathBuf,
}

impl SaveStore {
    /// 绑定指定存档根目录。
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// 返回存档根目录。
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// 生成唯一的游戏存档槽标识。
    fn generate_save_id(&self) -> String {
        let ts = current_unix_ms();
        let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed);
        format!("save_{ts}_{seq}")
    }

    /// 生成唯一的快照标识。
    fn generate_snapshot_id(&self, kind: SaveSnapshotKind) -> String {
        let ts = current_unix_ms();
        let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed);
        format!("{ts}_{seq}_{}", kind.as_str())
    }

    /// 返回第一层存档目录路径。
    fn save_dir(&self, save_id: &str) -> Result<PathBuf, SaveStoreError> {
        if !is_valid_file_id(save_id) {
            return Err(SaveStoreError::InvalidInput(format!(
                "非法的存档标识：{save_id}"
            )));
        }
        Ok(self.dir.join(save_id))
    }

    /// 返回快照文件路径。
    fn snapshot_path(&self, save_id: &str, snapshot_id: &str) -> Result<PathBuf, SaveStoreError> {
        let root = self.save_dir(save_id)?;
        if !is_valid_file_id(snapshot_id) {
            return Err(SaveStoreError::InvalidInput(format!(
                "非法的快照标识：{snapshot_id}"
            )));
        }
        Ok(root.join("snapshots").join(format!("{snapshot_id}.json")))
    }

    /// 扫描第一层全部存档槽位（按最后更新倒序；单个存档损坏时整体标记 `valid = false`）。
    pub fn list(&self) -> Result<Vec<GameSaveSummary>, SaveStoreError> {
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
            if name.starts_with('.') || !is_valid_file_id(name) {
                continue;
            }

            match self.inspect_slot(name, &path) {
                Ok(summary) => list.push(summary),
                Err(reason) => {
                    let modified_ms = entry
                        .metadata()
                        .ok()
                        .and_then(|metadata| metadata.modified().ok())
                        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                        .map_or(0, |duration| duration.as_millis() as u64);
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

    /// 读取单个存档槽位元信息与全部快照元信息。
    pub fn get_detail(&self, save_id: &str) -> Result<GameSaveDetail, SaveStoreError> {
        let dir = self.save_dir(save_id)?;
        if !dir.is_dir() {
            return Err(SaveStoreError::NotFound(format!("未找到存档：{save_id}")));
        }
        let (slot, snapshots) = self.read_verified_slot_headers(save_id, &dir)?;
        Ok(GameSaveDetail { slot, snapshots })
    }

    /// 加载指定存档的最新快照或指定 `snapshot_id` 的历史保存点。
    pub fn load(
        &self,
        save_id: &str,
        snapshot_id: Option<&str>,
    ) -> Result<LoadedSnapshot, SaveStoreError> {
        let dir = self.save_dir(save_id)?;
        if !dir.is_dir() {
            return Err(SaveStoreError::NotFound(format!("未找到存档：{save_id}")));
        }
        let (slot, headers) = self.read_verified_slot_headers(save_id, &dir)?;
        let target_id = snapshot_id
            .map(str::to_string)
            .or_else(|| headers.first().map(|meta| meta.id.clone()))
            .ok_or_else(|| SaveStoreError::Storage("存档不包含任何快照".to_string()))?;
        if !headers.iter().any(|meta| meta.id == target_id) {
            return Err(SaveStoreError::NotFound(format!(
                "未找到存档 {save_id} 的快照：{target_id}"
            )));
        }
        let path = self.snapshot_path(save_id, &target_id)?;
        let raw_snapshot: SnapshotFile = read_json(&path).map_err(SaveStoreError::Storage)?;
        let target = validate_snapshot_file(&target_id, raw_snapshot)?;
        Ok(LoadedSnapshot {
            slot,
            snapshot: target.meta,
            regions: target.regions,
            histories: target.histories,
            favorite_items: target.favorite_items,
        })
    }

    /// 创建新的游戏存档槽并写入首份快照。
    pub fn create_save(
        &self,
        name: String,
        draft: SnapshotDraft,
    ) -> Result<LoadedSnapshot, SaveStoreError> {
        let trimmed = name.trim().to_string();
        if trimmed.is_empty() {
            return Err(SaveStoreError::InvalidInput("存档名称不能为空".to_string()));
        }
        if draft.regions.is_empty() {
            return Err(SaveStoreError::InvalidInput(
                "快照草稿至少包含一个地区".to_string(),
            ));
        }
        fs::create_dir_all(&self.dir)
            .map_err(|err| SaveStoreError::Storage(format!("创建存档根目录失败：{err}")))?;

        let save_id = self.unique_save_id();
        let now = current_unix_ms();
        let slot = SaveSlotMeta {
            version: GAME_SAVE_FORMAT_VERSION,
            id: save_id.clone(),
            name: trimmed,
            created_at_ms: now,
            updated_at_ms: now,
        };
        let snapshot = self.build_snapshot(draft, 1, now)?;

        let tmp_dir = self.dir.join(format!(".{save_id}.tmp"));
        let result = (|| -> Result<(), SaveStoreError> {
            let _ = fs::remove_dir_all(&tmp_dir);
            fs::create_dir_all(tmp_dir.join("snapshots"))
                .map_err(|err| SaveStoreError::Storage(format!("创建临时存档目录失败：{err}")))?;
            write_json_atomic(&tmp_dir.join("save.json"), &slot)?;
            write_json_atomic(
                &tmp_dir
                    .join("snapshots")
                    .join(format!("{}.json", snapshot.meta.id)),
                &snapshot,
            )?;
            fs::rename(&tmp_dir, self.dir.join(&save_id))
                .map_err(|err| SaveStoreError::Storage(format!("提交新存档失败：{err}")))?;
            Ok(())
        })();
        if let Err(err) = result {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err(err);
        }
        Ok(LoadedSnapshot {
            slot,
            snapshot: snapshot.meta,
            regions: snapshot.regions,
            histories: snapshot.histories,
            favorite_items: snapshot.favorite_items,
        })
    }

    /// 在已有存档槽追加一份快照。
    ///
    /// 快照写入成功即代表保存成功；槽位元信息不参与本次提交，因此没有两段提交。
    pub fn append_snapshot(
        &self,
        save_id: &str,
        draft: SnapshotDraft,
    ) -> Result<LoadedSnapshot, SaveStoreError> {
        let dir = self.save_dir(save_id)?;
        if !dir.is_dir() {
            return Err(SaveStoreError::NotFound(format!(
                "目标存档不存在或已被删除：{save_id}"
            )));
        }
        let (mut slot, existing) = self.read_verified_slot_headers(save_id, &dir)?;
        let next_seq = existing
            .first()
            .map_or(1, |latest| latest.seq.saturating_add(1));
        let snapshot = self.build_snapshot(draft, next_seq, current_unix_ms())?;
        let snapshot_id = snapshot.meta.id.clone();
        let path = self.snapshot_path(save_id, &snapshot_id)?;
        if path.exists() {
            return Err(SaveStoreError::Storage(format!(
                "快照标识碰撞：{snapshot_id}"
            )));
        }
        fs::create_dir_all(dir.join("snapshots"))
            .map_err(|err| SaveStoreError::Storage(format!("创建快照目录失败：{err}")))?;
        write_json_atomic(&path, &snapshot)?;

        if snapshot.meta.kind == SaveSnapshotKind::Auto {
            prune_excess_auto_snapshots(&dir, &existing);
        }
        slot.updated_at_ms = slot.updated_at_ms.max(snapshot.meta.created_at_ms);
        Ok(LoadedSnapshot {
            slot,
            snapshot: snapshot.meta,
            regions: snapshot.regions,
            histories: snapshot.histories,
            favorite_items: snapshot.favorite_items,
        })
    }

    /// 重命名第一层游戏存档槽位。
    pub fn rename(&self, save_id: &str, new_name: &str) -> Result<SaveSlotMeta, SaveStoreError> {
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            return Err(SaveStoreError::InvalidInput("存档名称不能为空".to_string()));
        }
        let dir = self.save_dir(save_id)?;
        if !dir.is_dir() {
            return Err(SaveStoreError::NotFound(format!("未找到存档：{save_id}")));
        }
        let mut slot = self.read_slot_meta(&dir)?;
        slot.name = trimmed.to_string();
        slot.updated_at_ms = current_unix_ms();
        write_json_atomic(&dir.join("save.json"), &slot)?;
        Ok(slot)
    }

    /// 删除整个存档槽。先把目录原子移入隐藏回收区，清理失败不再影响可见状态。
    pub fn delete_save(&self, save_id: &str) -> Result<(), SaveStoreError> {
        let dir = self.save_dir(save_id)?;
        if !dir.is_dir() {
            return Err(SaveStoreError::NotFound(format!("未找到存档：{save_id}")));
        }
        let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed);
        let trash = self.dir.join(format!(".trash-{save_id}-{seq}"));
        fs::rename(&dir, &trash)
            .map_err(|err| SaveStoreError::Storage(format!("移出存档目录失败：{err}")))?;
        let _ = fs::remove_dir_all(&trash);
        Ok(())
    }

    /// 删除指定存档内的一条快照（禁止删除唯一保留的快照）。
    pub fn delete_snapshot(&self, save_id: &str, snapshot_id: &str) -> Result<(), SaveStoreError> {
        let dir = self.save_dir(save_id)?;
        let path = self.snapshot_path(save_id, snapshot_id)?;
        if !dir.is_dir() || !path.is_file() {
            return Err(SaveStoreError::NotFound(format!(
                "未找到快照：{snapshot_id}"
            )));
        }
        let (_, snapshots) = self.read_verified_slot_headers(save_id, &dir)?;
        if snapshots.len() <= 1 {
            return Err(SaveStoreError::InvalidInput(
                "不能删除存档内唯一保留的快照".to_string(),
            ));
        }
        fs::remove_file(&path)
            .map_err(|err| SaveStoreError::Storage(format!("删除快照失败：{err}")))?;
        Ok(())
    }

    /// 校验并读取槽位元信息与全部快照头部；任一快照损坏或字段缺失即整档报错。
    fn read_verified_slot_headers(
        &self,
        save_id: &str,
        dir: &Path,
    ) -> Result<(SaveSlotMeta, Vec<SnapshotMeta>), SaveStoreError> {
        let mut slot = self.read_slot_meta(dir)?;
        if slot.id != save_id {
            return Err(SaveStoreError::Storage(format!(
                "save.json 的存档标识 {} 与目录名 {save_id} 不一致",
                slot.id
            )));
        }
        let snapshots = self.scan_snapshot_headers(dir)?;
        if snapshots.is_empty() {
            return Err(SaveStoreError::Storage(
                "存档目录内不包含任何快照".to_string(),
            ));
        }
        slot.updated_at_ms = slot.updated_at_ms.max(snapshots[0].created_at_ms);
        Ok((slot, snapshots))
    }

    /// 读取并校验槽位 `save.json`。
    fn read_slot_meta(&self, dir: &Path) -> Result<SaveSlotMeta, SaveStoreError> {
        let slot: SaveSlotMeta =
            read_json(&dir.join("save.json")).map_err(SaveStoreError::Storage)?;
        validate_save_format_version(slot.version, "save.json")?;
        Ok(slot)
    }

    /// 严格扫描槽位内全部快照头部并按提交序号倒序排列。
    fn scan_snapshot_headers(&self, save_dir: &Path) -> Result<Vec<SnapshotMeta>, SaveStoreError> {
        let snaps_dir = save_dir.join("snapshots");
        if !snaps_dir.is_dir() {
            return Ok(Vec::new());
        }
        let entries = fs::read_dir(&snaps_dir)
            .map_err(|err| SaveStoreError::Storage(format!("读取快照目录失败：{err}")))?;
        let mut snapshots = Vec::new();
        for entry in entries {
            let entry = entry
                .map_err(|err| SaveStoreError::Storage(format!("扫描快照目录项失败：{err}")))?;
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if name.starts_with('.') {
                continue;
            }
            let Some(stem) = name.strip_suffix(".json") else {
                return Err(SaveStoreError::Storage(format!(
                    "不支持的快照文件：{name}（当前格式要求 snapshots/<id>.json）"
                )));
            };
            if !path.is_file() || !is_valid_file_id(stem) {
                return Err(SaveStoreError::Storage(format!(
                    "快照文件命名不合法：{name}"
                )));
            }
            let header: SnapshotHeaderFile = read_json(&path).map_err(SaveStoreError::Storage)?;
            snapshots.push(validate_snapshot_header(stem, header)?);
        }

        let mut seen_seq = BTreeSet::new();
        for meta in &snapshots {
            if !seen_seq.insert(meta.seq) {
                return Err(SaveStoreError::Storage(format!(
                    "存档包含重复的快照提交序号：{}",
                    meta.seq
                )));
            }
        }
        snapshots.sort_by(|a, b| b.seq.cmp(&a.seq).then_with(|| b.id.cmp(&a.id)));
        Ok(snapshots)
    }

    /// 为槽位列表构造摘要：全槽头部 fail-closed，并对最新一份快照执行完整布局校验。
    fn inspect_slot(&self, id: &str, dir: &Path) -> Result<GameSaveSummary, String> {
        let (slot, snapshots) = self
            .read_verified_slot_headers(id, dir)
            .map_err(|err| err.to_string())?;
        let latest = if let Some(latest_meta) = snapshots.first() {
            let path = self
                .snapshot_path(id, &latest_meta.id)
                .map_err(|err| err.to_string())?;
            let raw_snapshot: SnapshotFile = read_json(&path)?;
            let verified = validate_snapshot_file(&latest_meta.id, raw_snapshot)
                .map_err(|err| err.to_string())?;
            Some(verified.meta)
        } else {
            None
        };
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

    /// 由快照草稿构造完整落盘文档。
    fn build_snapshot(
        &self,
        draft: SnapshotDraft,
        seq: u64,
        now: u64,
    ) -> Result<SnapshotFile, SaveStoreError> {
        if draft.regions.is_empty() {
            return Err(SaveStoreError::InvalidInput(
                "快照草稿至少包含一个地区".to_string(),
            ));
        }
        if draft.regions.keys().ne(draft.histories.keys()) {
            return Err(SaveStoreError::InvalidInput(
                "快照草稿的地区存档与历史清单不一致".to_string(),
            ));
        }
        let snapshot_id = self.generate_snapshot_id(draft.kind);
        let regions_summary = summarize_regions(&draft.regions);
        let meta = SnapshotMeta {
            version: GAME_SAVE_FORMAT_VERSION,
            id: snapshot_id,
            seq,
            kind: draft.kind,
            label: draft.label,
            created_at_ms: now,
            tick: draft.tick,
            world_secs: draft.tick / TICKS_PER_SEC,
            active_region: draft.active_region,
            active_zones: draft.active_zones,
            regions: regions_summary,
        };
        Ok(SnapshotFile {
            meta,
            regions: draft.regions,
            histories: draft.histories,
            favorite_items: draft.favorite_items,
        })
    }

    /// 生成尚未被占用的存档槽标识。
    fn unique_save_id(&self) -> String {
        loop {
            let id = self.generate_save_id();
            if !self.dir.join(&id).exists() {
                return id;
            }
        }
    }
}

/// 刚追加 1 份自动快照后，根据已有倒序快照列表直接清理超出上限的较旧自动快照。
fn prune_excess_auto_snapshots(save_dir: &Path, existing_before_append: &[SnapshotMeta]) {
    let keep_old = AUTO_SAVE_MAX_COUNT.saturating_sub(1);
    for meta in existing_before_append
        .iter()
        .filter(|meta| meta.kind == SaveSnapshotKind::Auto)
        .skip(keep_old)
    {
        let path = save_dir.join("snapshots").join(format!("{}.json", meta.id));
        if let Err(err) = fs::remove_file(&path) {
            tracing::warn!(snapshot_id = %meta.id, "裁剪旧自动存档失败：{err}");
        }
    }
}

/// 校验单个地区的静态布局不存在阻塞性错误，并返回各基地校验报告。
pub(crate) fn validate_region_save_blocking(
    region: RegionId,
    save: &RegionSave,
) -> Result<Vec<ValidationReport>, String> {
    let region_name = CATALOG.region(region).name;
    let validations = save
        .validate()
        .map_err(|err| format!("地区 {region_name} 静态校验失败：{err}"))?;
    if validations.is_empty() {
        return Err(format!("地区 {region_name} 不包含任何工业基地"));
    }
    for report in &validations {
        if let Some(first_error) = report.errors().into_iter().next() {
            return Err(format!(
                "地区 {region_name} 基地 {} 存在阻塞布局错误：{first_error}",
                report.zone
            ));
        }
    }
    Ok(validations)
}

/// 校验快照元信息及地区/历史键集合的基础一致性。
fn validate_snapshot_meta_keys<'a>(
    expected_id: &str,
    meta: &SnapshotMeta,
    region_keys: impl Iterator<Item = &'a RegionId>,
    history_keys: impl Iterator<Item = &'a RegionId>,
    has_region: impl Fn(RegionId) -> bool,
) -> Result<(), SaveStoreError> {
    validate_save_format_version(meta.version, expected_id)?;
    if meta.id != expected_id {
        return Err(SaveStoreError::Storage(format!(
            "快照标识 {} 与文件名 {expected_id} 不一致",
            meta.id
        )));
    }
    if meta.seq == 0 {
        return Err(SaveStoreError::Storage(format!(
            "快照 {expected_id} 的提交序号必须为正整数"
        )));
    }
    if meta.regions.is_empty() {
        return Err(SaveStoreError::Storage(format!(
            "快照 {expected_id} 缺少地区清单"
        )));
    }
    if region_keys.ne(meta.regions.keys()) || history_keys.ne(meta.regions.keys()) {
        return Err(SaveStoreError::Storage(format!(
            "快照 {expected_id} 的地区、历史与元信息清单不一致"
        )));
    }
    if !has_region(meta.active_region) {
        return Err(SaveStoreError::Storage(format!(
            "快照 {expected_id} 的 active_region 不在地区清单中"
        )));
    }
    for region_def in CATALOG.regions() {
        if !has_region(region_def.id) {
            return Err(SaveStoreError::Storage(format!(
                "快照 {expected_id} 缺少地区：{}",
                region_def.id.as_str()
            )));
        }
    }
    Ok(())
}

/// 校验从磁盘读到的轻量快照头部，确保版本、地区清单与默认基地有效。
fn validate_snapshot_header(
    expected_id: &str,
    header: SnapshotHeaderFile,
) -> Result<SnapshotMeta, SaveStoreError> {
    let _ = header.favorite_items;
    validate_snapshot_meta_keys(
        expected_id,
        &header.meta,
        header.regions.keys(),
        header.histories.keys(),
        |region| header.regions.contains_key(&region),
    )?;
    for (&region, save) in &header.regions {
        if save.version != SAVE_FORMAT_VERSION {
            return Err(SaveStoreError::Storage(format!(
                "快照 {expected_id} 的地区 {} 版本 {} 不受支持（当前 {}）",
                region.as_str(),
                save.version,
                SAVE_FORMAT_VERSION
            )));
        }
        if save.region != region {
            return Err(SaveStoreError::Storage(format!(
                "快照 {expected_id} 的地区文件键与 region 字段不一致：{}",
                region.as_str()
            )));
        }
        if save.bases.is_empty() {
            return Err(SaveStoreError::Storage(format!(
                "地区 {} 不包含任何工业基地",
                CATALOG.region(region).name
            )));
        }
        let active_zone_valid = header
            .meta
            .active_zones
            .get(&region)
            .is_some_and(|zone| save.bases.contains_key(zone));
        if !active_zone_valid {
            return Err(SaveStoreError::Storage(format!(
                "快照 {expected_id} 中地区 {} 的默认基地无效",
                CATALOG.region(region).name
            )));
        }
    }
    for (&region, history) in &header.histories {
        if history.version != HISTORY_FORMAT_VERSION {
            return Err(SaveStoreError::Storage(format!(
                "快照 {expected_id} 的历史 {} 版本 {} 不受支持（当前 {}）",
                region.as_str(),
                history.version,
                HISTORY_FORMAT_VERSION
            )));
        }
    }
    Ok(header.meta)
}

/// 校验并整理从磁盘完整读入的目标快照文档（含静态布局校验）。
fn validate_snapshot_file(
    expected_id: &str,
    mut snapshot: SnapshotFile,
) -> Result<SnapshotFile, SaveStoreError> {
    validate_snapshot_meta_keys(
        expected_id,
        &snapshot.meta,
        snapshot.regions.keys(),
        snapshot.histories.keys(),
        |region| snapshot.regions.contains_key(&region),
    )?;
    for (&region, save) in &mut snapshot.regions {
        if save.version != SAVE_FORMAT_VERSION {
            return Err(SaveStoreError::Storage(format!(
                "快照 {expected_id} 的地区 {} 版本 {} 不受支持（当前 {}）",
                region.as_str(),
                save.version,
                SAVE_FORMAT_VERSION
            )));
        }
        if save.region != region {
            return Err(SaveStoreError::Storage(format!(
                "快照 {expected_id} 的地区文件键与 region 字段不一致：{}",
                region.as_str()
            )));
        }
        let validations =
            validate_region_save_blocking(region, save).map_err(SaveStoreError::Storage)?;
        let active_zone_valid = snapshot
            .meta
            .active_zones
            .get(&region)
            .is_some_and(|zone| validations.iter().any(|report| report.zone == *zone));
        if !active_zone_valid {
            return Err(SaveStoreError::Storage(format!(
                "快照 {expected_id} 中地区 {} 的默认基地无效",
                CATALOG.region(region).name
            )));
        }
    }
    for (&region, history) in &snapshot.histories {
        if history.version != HISTORY_FORMAT_VERSION {
            return Err(SaveStoreError::Storage(format!(
                "快照 {expected_id} 的历史 {} 版本 {} 不受支持（当前 {}）",
                region.as_str(),
                history.version,
                HISTORY_FORMAT_VERSION
            )));
        }
    }
    snapshot.meta.regions = summarize_regions(&snapshot.regions);
    Ok(snapshot)
}

/// 从完整地区存档构造前端使用轻量摘要。
fn summarize_regions(
    regions: &BTreeMap<RegionId, RegionSave>,
) -> BTreeMap<RegionId, SnapshotRegionSummary> {
    regions
        .iter()
        .map(|(&region, save)| {
            let building_count = save
                .bases
                .values()
                .map(|factory| factory.buildings.len())
                .sum();
            (
                region,
                SnapshotRegionSummary {
                    region_name: CATALOG.region(region).name.to_string(),
                    base_count: save.bases.len(),
                    building_count,
                    warehouse_item_kinds: save.warehouse.len(),
                },
            )
        })
        .collect()
}

/// 校验槽位或快照版本必须等于当前格式版本；旧格式直接按损坏处理。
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
