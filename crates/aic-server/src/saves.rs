//! 本地多存档三层目录存储层（`<data_dir>/saves/`）。
//!
//! 目录层级：
//! - 第一层：`<data_dir>/saves/<save_id>/save.json`（整份游戏存档槽位元信息，涵盖全游戏全部地区）；
//! - 第二层：`<data_dir>/saves/<save_id>/snapshots/<snapshot_id>/snapshot.json`（按时间排列的每次保存，区分手动与自动存档）；
//! - 第三层：同快照目录下的 `regions/<region>.json`（原生 `RegionSave`）与 `history/<region>.json`（多级生产历史桶）。
//!
//! 写入统一先落盘到临时目录再原子重命名，避免写入中断破坏历史保存点；
//! 自动存档按固定上限滚动清理最旧条目，手动存档永久保留。

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use aic_data::{CATALOG, RegionId};
use aic_sim::{RegionSave, TICKS_PER_SEC, atomic_write_string};
use serde::{Deserialize, Serialize};

use crate::history::RegionHistory;

/// 存档槽位与快照元数据格式版本号。
pub const GAME_SAVE_FORMAT_VERSION: u32 = 2;
/// 自动存档触发周期（10 分钟 = 600 秒真实游玩时间）。
pub const AUTO_SAVE_INTERVAL_SECS: u64 = 600;
/// 单个游戏存档下自动存档的最大保留份数（超出自动清理最旧自动存档）。
pub const AUTO_SAVE_MAX_COUNT: usize = 10;

/// 同毫秒内生成唯一标识的递增序列号。
static ID_SEQ: AtomicU64 = AtomicU64::new(0);

/// 单次保存记录的来源类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SaveSnapshotKind {
    /// 玩家显式触发的手动保存或初始建档（永久保留）。
    Manual,
    /// 后台按 10 分钟周期触发的自动存档（按上限滚动清理）。
    Auto,
}

impl SaveSnapshotKind {
    /// 返回用于快照目录后缀的简短标识。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Auto => "auto",
        }
    }
}

/// 第一层：游戏存档槽位持久化元信息（`<save_id>/save.json`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveSlotMeta {
    /// 存档格式版本号。
    #[serde(default = "default_format_version")]
    pub version: u32,
    /// 存档唯一目录标识。
    pub id: String,
    /// 玩家可读存档名称。
    pub name: String,
    /// 存档创建时间戳（Unix 毫秒）。
    pub created_at_ms: u64,
    /// 最近一次保存或重命名时间戳（Unix 毫秒）。
    pub updated_at_ms: u64,
    /// 最新一次保存对应的第二层快照标识。
    pub latest_snapshot_id: String,
}

fn default_format_version() -> u32 {
    GAME_SAVE_FORMAT_VERSION
}

/// 单个地区在快照元数据中的轻量概况。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotRegionSummary {
    /// 所属地区中文名。
    pub region_name: String,
    /// 地区包含的工业基地数量。
    pub base_count: usize,
    /// 地区全部基地建筑总数。
    pub building_count: usize,
    /// 地区共享总仓当前非零物品种类数。
    pub warehouse_item_kinds: usize,
}

/// 第二层：单次时间线保存点的元信息（`snapshots/<snapshot_id>/snapshot.json`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotMeta {
    /// 快照格式版本号。
    #[serde(default = "default_format_version")]
    pub version: u32,
    /// 快照唯一标识（同时作为目录名）。
    pub id: String,
    /// 保存来源（手动保存或自动存档）。
    pub kind: SaveSnapshotKind,
    /// 可选保存备注（如「初始建档」「手动保存」）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// 本次保存时间戳（Unix 毫秒）。
    pub created_at_ms: u64,
    /// 全游戏统一世界拍号（取全部地区最小拍号对齐）。
    pub tick: u64,
    /// 统一世界累计运行秒数。
    pub world_secs: u64,
    /// 保存时玩家正在查看的地区。
    pub active_region: RegionId,
    /// 各地区各自上次查看的基地 `zone`。
    pub active_zones: BTreeMap<RegionId, String>,
    /// 各地区建筑与库存概况摘要。
    pub regions: BTreeMap<RegionId, SnapshotRegionSummary>,
}

/// 第三层：单次保存点的完整内存数据包（包含各地区独立 `RegionSave` 与 `RegionHistory`）。
#[derive(Debug, Clone)]
pub struct LoadedSnapshot {
    /// 所属第一层存档槽位元信息。
    pub slot: SaveSlotMeta,
    /// 当前加载的第二层快照元信息。
    pub snapshot: SnapshotMeta,
    /// 各地区独立实体布局、总仓与物理运行态快照。
    pub regions: BTreeMap<RegionId, RegionSave>,
    /// 各地区独立多级生产历史统计。
    pub histories: BTreeMap<RegionId, RegionHistory>,
}

/// 存档列表条目摘要（支持单条损坏目录隔离）。
#[derive(Debug, Clone, Serialize)]
pub struct GameSaveSummary {
    /// 存档唯一标识。
    pub id: String,
    /// 玩家可读存档名称。
    pub name: String,
    /// 存档创建时间戳（Unix 毫秒）。
    pub created_at_ms: u64,
    /// 最后保存时间戳（Unix 毫秒）。
    pub updated_at_ms: u64,
    /// 当前第二层保存记录总数。
    pub snapshot_count: usize,
    /// 最新一次保存的元数据摘要（损坏时为 `None`）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest: Option<SnapshotMeta>,
    /// 存档是否完整可用。
    pub valid: bool,
    /// 存档损坏时的中文错误原因。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// 单个游戏存档的详情视图（第一层元信息 + 全部第二层时间线保存列表）。
#[derive(Debug, Clone, Serialize)]
pub struct GameSaveDetail {
    /// 第一层存档槽位元信息。
    pub slot: SaveSlotMeta,
    /// 第二层全部历史保存记录（按时间倒序排列）。
    pub snapshots: Vec<SnapshotMeta>,
}

/// 存档存储层错误分类。
#[derive(Debug)]
pub enum SaveStoreError {
    /// 存档或快照标识/名称不合法。
    InvalidInput(String),
    /// 目标存档或快照不存在。
    NotFound(String),
    /// 磁盘 IO 或 JSON 读写错误。
    Storage(String),
}

/// 面向 `<data_dir>/saves/` 的三层本地多存档读写器。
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

    /// 返回存档根目录路径。
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// 校验存档或快照目录标识是否安全（仅允许 `1..=64` 位 ASCII 小写字母、数字、`-` 与 `_`）。
    pub fn is_valid_id(id: &str) -> bool {
        !id.is_empty()
            && id.len() <= 64
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
    }

    /// 生成唯一的整游存档标识（如 `save-1734231429000-0`）。
    pub fn generate_save_id(&self) -> String {
        let ts = current_unix_ms();
        let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed);
        format!("save-{ts}-{seq}")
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

    /// 扫描第一层全部游戏存档槽位（按最后更新时间倒序，损坏目录单条隔离）。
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

    /// 读取单个游戏存档槽位元信息及其全部第二层时间线保存列表（按时间倒序）。
    pub fn get_detail(&self, save_id: &str) -> Result<GameSaveDetail, SaveStoreError> {
        let dir = self.save_dir(save_id)?;
        if !dir.is_dir() {
            return Err(SaveStoreError::NotFound(format!("未找到存档：{save_id}")));
        }
        let mut slot =
            read_json::<SaveSlotMeta>(&dir.join("save.json")).map_err(SaveStoreError::Storage)?;
        slot.id = save_id.to_string();
        let snapshots = self.scan_snapshots(&dir)?;
        Ok(GameSaveDetail { slot, snapshots })
    }

    /// 加载指定存档的最新快照（或指定 `snapshot_id` 的历史保存点）及其第三层全部地区内容。
    pub fn load(
        &self,
        save_id: &str,
        snapshot_id: Option<&str>,
    ) -> Result<LoadedSnapshot, SaveStoreError> {
        let detail = self.get_detail(save_id)?;
        let target_id = match snapshot_id {
            Some(id) => id.to_string(),
            None => {
                if !detail.slot.latest_snapshot_id.is_empty()
                    && detail
                        .snapshots
                        .iter()
                        .any(|s| s.id == detail.slot.latest_snapshot_id)
                {
                    detail.slot.latest_snapshot_id.clone()
                } else {
                    detail
                        .snapshots
                        .first()
                        .map(|s| s.id.clone())
                        .ok_or_else(|| {
                            SaveStoreError::Storage("存档内没有任何可用快照".to_string())
                        })?
                }
            }
        };

        let snap_dir = self.snapshot_dir(save_id, &target_id)?;
        if !snap_dir.is_dir() {
            return Err(SaveStoreError::NotFound(format!(
                "未找到存档 {save_id} 的快照：{target_id}"
            )));
        }

        let mut snapshot = read_json::<SnapshotMeta>(&snap_dir.join("snapshot.json"))
            .map_err(SaveStoreError::Storage)?;
        snapshot.id = target_id;

        let regions_dir = snap_dir.join("regions");
        let history_dir = snap_dir.join("history");
        let mut regions = BTreeMap::new();
        let mut histories = BTreeMap::new();

        for region_def in CATALOG.regions() {
            let region = region_def.id;
            let region_path = regions_dir.join(format!("{}.json", region.as_str()));
            if !region_path.is_file() {
                continue;
            }
            let save = RegionSave::from_file(&region_path)
                .map_err(|err| SaveStoreError::Storage(format!("读取地区存档失败：{err}")))?;
            regions.insert(region, save);

            let history_path = history_dir.join(format!("{}.json", region.as_str()));
            let history = if history_path.is_file() {
                read_json::<RegionHistory>(&history_path).unwrap_or_default()
            } else {
                RegionHistory::default()
            };
            histories.insert(region, history);
        }

        if regions.is_empty() {
            return Err(SaveStoreError::Storage(
                "快照目录内未包含任何地区数据".to_string(),
            ));
        }

        Ok(LoadedSnapshot {
            slot: detail.slot,
            snapshot,
            regions,
            histories,
        })
    }

    /// 创建全新的第一层存档槽位并写入首份第二层快照（含全部地区与初始历史）。
    #[allow(clippy::too_many_arguments)]
    pub fn create_save(
        &self,
        name: String,
        active_region: RegionId,
        active_zones: BTreeMap<RegionId, String>,
        regions: BTreeMap<RegionId, RegionSave>,
        histories: BTreeMap<RegionId, RegionHistory>,
        tick: u64,
        label: Option<String>,
    ) -> Result<LoadedSnapshot, SaveStoreError> {
        let trimmed = name.trim().to_string();
        if trimmed.is_empty() {
            return Err(SaveStoreError::InvalidInput("存档名称不能为空".to_string()));
        }
        let save_id = self.generate_save_id();
        let now = current_unix_ms();
        let slot = SaveSlotMeta {
            version: GAME_SAVE_FORMAT_VERSION,
            id: save_id.clone(),
            name: trimmed,
            created_at_ms: now,
            updated_at_ms: now,
            latest_snapshot_id: String::new(),
        };
        self.write_snapshot_inner(
            slot,
            SaveSnapshotKind::Manual,
            label,
            active_region,
            active_zones,
            regions,
            histories,
            tick,
        )
    }

    /// 在已有游戏存档槽位下追加一份新的第二层时间线快照（支持手动保存与自动存档）。
    #[allow(clippy::too_many_arguments)]
    pub fn append_snapshot(
        &self,
        save_id: &str,
        override_name: Option<String>,
        kind: SaveSnapshotKind,
        label: Option<String>,
        active_region: RegionId,
        active_zones: BTreeMap<RegionId, String>,
        regions: BTreeMap<RegionId, RegionSave>,
        histories: BTreeMap<RegionId, RegionHistory>,
        tick: u64,
    ) -> Result<LoadedSnapshot, SaveStoreError> {
        let dir = self.save_dir(save_id)?;
        let now = current_unix_ms();
        let mut slot = if dir.join("save.json").is_file() {
            let mut existing = read_json::<SaveSlotMeta>(&dir.join("save.json"))
                .map_err(SaveStoreError::Storage)?;
            existing.id = save_id.to_string();
            existing
        } else {
            SaveSlotMeta {
                version: GAME_SAVE_FORMAT_VERSION,
                id: save_id.to_string(),
                name: override_name
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| "未命名存档".to_string()),
                created_at_ms: now,
                updated_at_ms: now,
                latest_snapshot_id: String::new(),
            }
        };
        if let Some(new_name) = override_name {
            let trimmed = new_name.trim();
            if !trimmed.is_empty() {
                slot.name = trimmed.to_string();
            }
        }
        slot.updated_at_ms = now;

        self.write_snapshot_inner(
            slot,
            kind,
            label,
            active_region,
            active_zones,
            regions,
            histories,
            tick,
        )
    }

    /// 重命名第一层游戏存档槽位。
    pub fn rename(&self, save_id: &str, new_name: &str) -> Result<SaveSlotMeta, SaveStoreError> {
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
        slot.id = save_id.to_string();
        slot.name = trimmed.to_string();
        slot.updated_at_ms = current_unix_ms();
        write_json_atomic(&meta_path, &slot)?;
        Ok(slot)
    }

    /// 删除整个第一层存档目录（含全部历史快照）。
    pub fn delete_save(&self, save_id: &str) -> Result<(), SaveStoreError> {
        let dir = self.save_dir(save_id)?;
        if !dir.is_dir() {
            return Err(SaveStoreError::NotFound(format!("未找到存档：{save_id}")));
        }
        fs::remove_dir_all(&dir)
            .map_err(|err| SaveStoreError::Storage(format!("删除存档目录失败：{err}")))
    }

    /// 删除指定存档内的单条第二层快照（若删除的恰好是最新快照，则自动回退指向次新快照）。
    pub fn delete_snapshot(&self, save_id: &str, snapshot_id: &str) -> Result<(), SaveStoreError> {
        let save_dir = self.save_dir(save_id)?;
        let snap_dir = self.snapshot_dir(save_id, snapshot_id)?;
        if !snap_dir.is_dir() {
            return Err(SaveStoreError::NotFound(format!(
                "未找到快照：{snapshot_id}"
            )));
        }
        fs::remove_dir_all(&snap_dir)
            .map_err(|err| SaveStoreError::Storage(format!("删除快照目录失败：{err}")))?;

        let meta_path = save_dir.join("save.json");
        if meta_path.is_file()
            && let Ok(mut slot) = read_json::<SaveSlotMeta>(&meta_path)
            && slot.latest_snapshot_id == snapshot_id
        {
            let remaining = self.scan_snapshots(&save_dir)?;
            slot.latest_snapshot_id = remaining.first().map(|s| s.id.clone()).unwrap_or_default();
            slot.updated_at_ms = current_unix_ms();
            write_json_atomic(&meta_path, &slot)?;
        }
        Ok(())
    }

    /// 核心原子写盘实现：先写入临时快照目录，再原子重命名入位，并更新槽位指针与滚动清理旧自动存档。
    #[allow(clippy::too_many_arguments)]
    fn write_snapshot_inner(
        &self,
        mut slot: SaveSlotMeta,
        kind: SaveSnapshotKind,
        label: Option<String>,
        active_region: RegionId,
        active_zones: BTreeMap<RegionId, String>,
        regions: BTreeMap<RegionId, RegionSave>,
        histories: BTreeMap<RegionId, RegionHistory>,
        tick: u64,
    ) -> Result<LoadedSnapshot, SaveStoreError> {
        let save_dir = self.save_dir(&slot.id)?;
        let snaps_root = save_dir.join("snapshots");
        fs::create_dir_all(&snaps_root)
            .map_err(|err| SaveStoreError::Storage(format!("创建快照目录失败：{err}")))?;

        let now = current_unix_ms();
        let snapshot_id = self.generate_snapshot_id(kind);
        let region_summaries = regions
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
            kind,
            label,
            created_at_ms: now,
            tick,
            world_secs: tick / TICKS_PER_SEC,
            active_region,
            active_zones,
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
            for (&rid, save) in &regions {
                let path = reg_dir.join(format!("{}.json", rid.as_str()));
                save.save_to_file(&path)
                    .map_err(|err| SaveStoreError::Storage(format!("写入地区存档失败：{err}")))?;
            }
            for (&rid, hist) in &histories {
                let path = hist_dir.join(format!("{}.json", rid.as_str()));
                write_json_atomic(&path, hist)?;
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

        slot.latest_snapshot_id = snapshot_id;
        slot.updated_at_ms = now;
        write_json_atomic(&save_dir.join("save.json"), &slot)?;

        if kind == SaveSnapshotKind::Auto {
            let _ = self.prune_auto_snapshots(&save_dir);
        }

        Ok(LoadedSnapshot {
            slot,
            snapshot,
            regions,
            histories,
        })
    }

    /// 检查并构造单个第一层存档槽位的列表摘要。
    fn inspect_slot(&self, id: &str, dir: &Path) -> Result<GameSaveSummary, String> {
        let mut slot = read_json::<SaveSlotMeta>(&dir.join("save.json"))?;
        slot.id = id.to_string();
        let snapshots = self.scan_snapshots(dir).map_err(|err| match err {
            SaveStoreError::InvalidInput(m)
            | SaveStoreError::NotFound(m)
            | SaveStoreError::Storage(m) => m,
        })?;
        let latest = snapshots
            .iter()
            .find(|s| s.id == slot.latest_snapshot_id)
            .or_else(|| snapshots.first())
            .cloned();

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

    /// 扫描指定存档下所有合法的第二层快照元数据，按时间倒序排列。
    fn scan_snapshots(&self, save_dir: &Path) -> Result<Vec<SnapshotMeta>, SaveStoreError> {
        let snaps_dir = save_dir.join("snapshots");
        if !snaps_dir.is_dir() {
            return Ok(Vec::new());
        }
        let entries = fs::read_dir(&snaps_dir)
            .map_err(|err| SaveStoreError::Storage(format!("读取快照列表失败：{err}")))?;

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
            if let Ok(mut meta) = read_json::<SnapshotMeta>(&path.join("snapshot.json")) {
                meta.id = name.to_string();
                list.push(meta);
            }
        }

        list.sort_by(|a, b| {
            b.created_at_ms
                .cmp(&a.created_at_ms)
                .then_with(|| b.id.cmp(&a.id))
        });
        Ok(list)
    }

    /// 清理超出 `AUTO_SAVE_MAX_COUNT` 的最旧自动存档（绝不删除手动保存）。
    fn prune_auto_snapshots(&self, save_dir: &Path) -> Result<(), SaveStoreError> {
        let all = self.scan_snapshots(save_dir)?;
        let auto_list: Vec<&SnapshotMeta> = all
            .iter()
            .filter(|s| s.kind == SaveSnapshotKind::Auto)
            .collect();
        if auto_list.len() <= AUTO_SAVE_MAX_COUNT {
            return Ok(());
        }
        for stale in &auto_list[AUTO_SAVE_MAX_COUNT..] {
            let dir = save_dir.join("snapshots").join(&stale.id);
            let _ = fs::remove_dir_all(dir);
        }
        Ok(())
    }
}

/// 返回当前系统 Unix 毫秒时间戳。
pub fn current_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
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
