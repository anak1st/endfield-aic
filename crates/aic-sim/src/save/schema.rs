//! 地区工业存档（`RegionSave`）及完整离散运行态快照数据结构。
//!
//! 存档由「静态地区与多基地实体布局」和「可选动态运行态快照（`WorldSnapshot`）」两部分组成：
//! - 刚由蓝图落位或新建的初始存档不包含运行态（`runtime = None`），代表 `tick = 0` 冷启动态；
//! - 每次仿真推演结束后产出携带最新 `WorldSnapshot` 的新存档，支持后续无损断点续跑或手工编辑后鲁棒恢复。

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use aic_data::{
    BaseAreaDef, BaseKind, BuildingId, CATALOG, EnvironmentEmission, ItemId, RecipeId, RegionId,
};
use serde::{Deserialize, Serialize};

use crate::compiler::{ChannelKind, LogisticsNodeKind};
use crate::error::SimError;
use crate::factory::{BaseFactory, BuildingPlacement};
use crate::world::TICKS_PER_SEC;

/// 原子写盘临时文件递增计数器（避免同进程并发写盘文件名冲突）。
static ATOMIC_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// 当前存档格式版本号。
pub const SAVE_FORMAT_VERSION: u32 = 1;

/// 辅助序列化判定：数值为 `0` 时省略以保持存档 JSON 紧凑。
fn is_zero_u64(v: &u64) -> bool {
    *v == 0
}

/// 辅助序列化判定：数值为 `0` 时省略以保持存档 JSON 紧凑。
fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

/// 辅助序列化判定：数值为 `0` 时省略以保持存档 JSON 紧凑。
fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

/// 辅助序列化判定：数值为 `0` 时省略以保持存档 JSON 紧凑。
fn is_zero_usize(v: &usize) -> bool {
    *v == 0
}

/// 辅助序列化判定：布尔为 `false` 时省略。
fn is_false(v: &bool) -> bool {
    !*v
}

/// 整区工业游戏存档：贯穿「蓝图落位 → 存档 → 仿真推演 → 新存档」的核心领域对象。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegionSave {
    /// 存档格式版本号（默认为 `SAVE_FORMAT_VERSION`）。
    #[serde(default = "default_save_version")]
    pub version: u32,
    /// 所属地区标识。
    pub region: RegionId,
    /// 地区共享总仓当前库存（冷启动时为初始库存；仿真结束后实时更新为末尾库存）。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub warehouse: BTreeMap<ItemId, u64>,
    /// 本地区各工业基地实体建设布局（键为基地所属区域标识 `zone`，如 `"city"`、`"yinglongguan"`）。
    pub bases: BTreeMap<String, BaseFactory>,
    /// 可选：离散运行态快照（初始存档为 `None`，仿真推进后写入最新状态）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runtime: Option<WorldSnapshot>,
}

fn default_save_version() -> u32 {
    SAVE_FORMAT_VERSION
}

impl RegionSave {
    /// 创建一份尚未推进的空白地区存档（`runtime = None`，不含任何基地条目）。
    pub fn new(region: RegionId) -> Self {
        Self {
            version: SAVE_FORMAT_VERSION,
            region,
            warehouse: BTreeMap::new(),
            bases: BTreeMap::new(),
            runtime: None,
        }
    }

    /// 创建一份包含该地区全部工业基地的开局存档：每座基地居中预置协议核心或次级核心，开箱可合法编译运行。
    pub fn new_blank_region(region: RegionId) -> Self {
        let mut save = Self::new(region);
        let region_def = CATALOG.region(region);
        for base in region_def.bases {
            let core_kind = match base.kind {
                BaseKind::MainBase => BuildingId::ProtocolCore,
                BaseKind::SubBase => BuildingId::ProtocolCoreSub,
            };
            let core_def = CATALOG.building(core_kind);
            let cx = base.width.saturating_sub(core_def.width as u16) / 2;
            let cy = base.height.saturating_sub(core_def.height as u16) / 2;
            let factory = BaseFactory {
                buildings: vec![BuildingPlacement {
                    kind: core_kind,
                    pos: [cx, cy],
                    rot: 0,
                    mode: None,
                    item: None,
                    rate: None,
                    limit: None,
                    disabled: false,
                    storage_mode: false,
                    initial_items: BTreeMap::new(),
                    projections: Vec::new(),
                    auto_clear: false,
                    outputs: BTreeMap::new(),
                    source: None,
                    sink: false,
                }],
                ..BaseFactory::default()
            };
            save.bases.insert(base.zone.to_string(), factory);
        }
        save
    }

    /// 由一组 `(基地规格, 基地实体工厂)` 装配一份初始存档，并自动合并各基地声明的冷启动总仓库存。
    pub fn from_bases(region: RegionId, bases: &[(&BaseAreaDef, &BaseFactory)]) -> Self {
        let mut save = Self::new(region);
        for &(base_def, factory) in bases {
            for (&item, &count) in &factory.initial_warehouse {
                let entry = save.warehouse.entry(item).or_insert(0);
                *entry = (*entry).max(count);
            }
            save.bases
                .insert(base_def.zone.to_string(), factory.clone());
        }
        save
    }

    /// 从 JSON 字符串反序列化地区存档，并校验格式版本号处于当前支持范围。
    pub fn from_json_str(content: &str, path_hint: &Path) -> Result<Self, SimError> {
        let save: Self = serde_json::from_str(content).map_err(|source| SimError::Json {
            path: path_hint.to_path_buf(),
            source,
        })?;
        if save.version == 0 || save.version > SAVE_FORMAT_VERSION {
            return Err(SimError::UnsupportedSaveVersion {
                path: path_hint.to_path_buf(),
                found: save.version,
                supported: SAVE_FORMAT_VERSION,
            });
        }
        Ok(save)
    }

    /// 从磁盘 JSON 文件读取地区存档。
    pub fn from_file(path: &Path) -> Result<Self, SimError> {
        let content = fs::read_to_string(path).map_err(|source| SimError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_json_str(&content, path)
    }

    /// 序列化为格式化 JSON 字符串。
    pub fn to_json_pretty(&self, path_hint: &Path) -> Result<String, SimError> {
        serde_json::to_string_pretty(self).map_err(|source| SimError::Json {
            path: path_hint.to_path_buf(),
            source,
        })
    }

    /// 将存档以「同目录临时文件写入 + 原子重命名替换」方式持久化到磁盘 JSON 文件。
    pub fn save_to_file(&self, path: &Path) -> Result<(), SimError> {
        let content = self.to_json_pretty(path)?;
        atomic_write_string(path, &content)
    }

    /// 按地区内置基地顺序解析并返回全部 `(BaseAreaDef, &BaseFactory)` 列表。
    pub fn ordered_bases(&self) -> Result<Vec<(&'static BaseAreaDef, &BaseFactory)>, SimError> {
        if self.bases.is_empty() {
            return Err(SimError::EmptyRegionFactory);
        }
        let region_def = CATALOG.region(self.region);
        let mut resolved = Vec::with_capacity(self.bases.len());
        for (zone, factory) in &self.bases {
            let base = CATALOG
                .base(self.region, zone)
                .ok_or_else(|| SimError::UnknownBase {
                    region: self.region,
                    zone: zone.clone(),
                })?;
            resolved.push((base, factory));
        }
        resolved.sort_by_key(|(b, _)| {
            region_def
                .bases
                .iter()
                .position(|x| x.zone == b.zone)
                .unwrap_or(usize::MAX)
        });
        Ok(resolved)
    }

    /// 提取存档概览信息（地区、世界时刻、各基地概况及当前共享总仓库存）。
    pub fn summary(&self) -> Result<SaveSummary, SimError> {
        let ordered = self.ordered_bases()?;
        let bases = ordered
            .iter()
            .map(|(base, factory)| SaveBaseSummary {
                zone: base.zone.to_string(),
                zone_name: base.zone_name.to_string(),
                base_name: base.name.to_string(),
                width: base.width,
                height: base.height,
                building_count: factory.buildings.len(),
                belt_segments: factory.belts.len(),
                pipe_segments: factory.pipes.len(),
            })
            .collect();
        let (tick, has_runtime, power_outage, in_transit_items) = match &self.runtime {
            Some(rt) => {
                let transit = rt.nodes.iter().map(|n| n.cells.len()).sum();
                (rt.tick, true, rt.power_outage, transit)
            }
            None => (0, false, false, 0),
        };
        Ok(SaveSummary {
            version: self.version,
            region: self.region,
            tick,
            world_secs: tick / TICKS_PER_SEC,
            has_runtime,
            power_outage,
            in_transit_items,
            bases,
            warehouse: self.warehouse.clone(),
        })
    }
}

/// 存档概览摘要（用于 CLI `aic sim info` 或外部工具快速查看存档状态）。
#[derive(Debug, Clone, Serialize)]
pub struct SaveSummary {
    /// 存档格式版本号。
    pub version: u32,
    /// 所属地区标识。
    pub region: RegionId,
    /// 世界当前离散拍号。
    pub tick: u64,
    /// 世界累计运行总秒数。
    pub world_secs: u64,
    /// 是否包含已推进的离散运行态快照。
    pub has_runtime: bool,
    /// 当前是否处于全区断电状态。
    pub power_outage: bool,
    /// 当前物流网络中的在途物品格总数。
    pub in_transit_items: usize,
    /// 存档内包含的各座基地概况。
    pub bases: Vec<SaveBaseSummary>,
    /// 地区共享总仓当前非零库存表。
    pub warehouse: BTreeMap<ItemId, u64>,
}

/// 存档摘要中的单座基地概况。
#[derive(Debug, Clone, Serialize)]
pub struct SaveBaseSummary {
    /// 区域标识。
    pub zone: String,
    /// 区域中文名。
    pub zone_name: String,
    /// 建设点中文名。
    pub base_name: String,
    /// 基地网格宽度。
    pub width: u16,
    /// 基地网格高度。
    pub height: u16,
    /// 基地内已摆放建筑与物流功能件数量。
    pub building_count: usize,
    /// 传送带折线段数量。
    pub belt_segments: usize,
    /// 高架管道折线段数量。
    pub pipe_segments: usize,
}

/// 全地区离散运行态完整快照（与观测统计解耦，所有条目均携带语义坐标锚点以便编辑后鲁棒恢复）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldSnapshot {
    /// 当前世界累计离散拍号（每拍 0.5 秒）。
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub tick: u64,
    /// 当前是否处于全区断电停机状态。
    #[serde(default, skip_serializing_if = "is_false")]
    pub power_outage: bool,
    /// 连续断电累计 tick 数。
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub consecutive_blackout_ticks: u64,
    /// 随机分支产出伪随机数状态（仅开启随机仿真时记录）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rng_state: Option<u64>,
    /// 有限自然资源的 `1/6` 余数与可用配额池快照。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub quotas: BTreeMap<ItemId, QuotaSnapshot>,
    /// 所有状态设备的物理运行态快照（仅记录非默认态设备以保持紧凑）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub devices: Vec<DeviceSnapshot>,
    /// 所有物流节点的控制态与稀疏在途格槽快照（仅记录有状态或有在途物品的节点）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nodes: Vec<NodeSnapshot>,
    /// 阵列投影区的确定性百分比余数累加器快照。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub formations: Vec<FormationSnapshot>,
}

/// 单项有限自然资源配额池快照。
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct QuotaSnapshot {
    /// `1/6` 单位余数累加器。
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub sixth_remainder: u64,
    /// 当前可用配额存量（流体/气体外部资源使用）。
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub available: u64,
}

/// 单个生产或发电配方通道的快照。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActiveChannelSnapshot {
    /// 当前正在执行或输出阻塞中的配方标识。
    pub recipe: RecipeId,
    /// 剩余加工 tick 数（`0` 表示已完工但等待输出槽腾出空间）。
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub remaining_ticks: u32,
    /// 已锁定的随机分支下标（确定性配方为 `None`）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_branch: Option<u8>,
}

/// 单个设备内部缓存槽位快照（保留原始槽位顺序以保证多槽出料逐 tick 确定性）。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct SlotSnapshot {
    /// 槽位中的物品标识。
    pub item: ItemId,
    /// 当前堆叠数量。
    pub count: u32,
}

/// 单台状态设备的语义锚定物理运行态快照。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceSnapshot {
    /// 所属基地的区域标识。
    pub zone: String,
    /// 建筑类型标识。
    pub kind: BuildingId,
    /// 建筑左上角网格坐标 `[x, y]`。
    pub pos: [u16; 2],
    /// 输入缓存（对反应池/协议储存箱/暗管亦为主共享缓存，按槽位顺序记录）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<SlotSnapshot>,
    /// 输出缓存（按槽位顺序记录）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outputs: Vec<SlotSnapshot>,
    /// 激活口专用缓存（按槽位顺序记录）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activation: Vec<SlotSnapshot>,
    /// 当前激活状态最大剩余 tick（与 `activation_channels` 同步维护，便于兼容旧存档）。
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub active_ticks: u32,
    /// 激活口各待结算消耗的剩余 tick 列表。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activation_channels: Vec<u32>,
    /// 环境发射器当前生效的环境域类型。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_emission: Option<EnvironmentEmission>,
    /// 正在运行或阻塞中的配方通道列表。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub channels: Vec<ActiveChannelSnapshot>,
    /// 多路输出轮询游标。
    #[serde(default, skip_serializing_if = "is_zero_usize")]
    pub out_cursor: usize,
    /// 端口级通道冷却计时器列表。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub port_cooldowns: Vec<u8>,
}

/// 单个非空物流格槽的稀疏快照。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct CellSnapshot {
    /// 在所属物流节点内部的相对格槽下标（`0..cell_len`）。
    #[serde(default, skip_serializing_if = "is_zero_usize")]
    pub offset: usize,
    /// 当前槽内物品标识。
    pub item: ItemId,
    /// 剩余移出冷却 tick。
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub cooldown: u8,
}

/// 单个物流节点的语义锚定状态与稀疏格槽快照。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeSnapshot {
    /// 所属基地的区域标识。
    pub zone: String,
    /// 所属通道类型（传送带或管道）。
    pub channel: ChannelKind,
    /// 节点功能类别。
    pub kind: LogisticsNodeKind,
    /// 起点网格坐标。
    pub start_pos: [u16; 2],
    /// 终点网格坐标。
    pub end_pos: [u16; 2],
    /// 节点总格槽长度。
    pub cell_len: usize,
    /// 分流器轮询游标。
    #[serde(default, skip_serializing_if = "is_zero_usize")]
    pub out_cursor: usize,
    /// 汇流器轮询游标。
    #[serde(default, skip_serializing_if = "is_zero_usize")]
    pub in_cursor: usize,
    /// 准入口当前 10s 窗口剩余配额。
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub window_quota: u32,
    /// 准入口 `1/6` 余数累加器。
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub window_rem: u32,
    /// 准入口定量通行累计已放行件数。
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub total_passed: u32,
    /// 稀疏在途格槽列表（仅记录非空格槽）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cells: Vec<CellSnapshot>,
}

/// 单个明晦投影阵列区的余数累加器快照。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormationSnapshot {
    /// 所属基地的区域标识。
    pub zone: String,
    /// 投影区世界坐标矩形 `[x, y, width, height]`。
    pub rect: [u16; 4],
    /// 确定性百分比余数累加器。
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub accum: u64,
}

/// 将文本以「同目录临时文件写入并落盘 + 原子重命名替换」方式写入目标路径，避免半写损坏。
pub fn atomic_write_string(path: &Path, content: &str) -> Result<(), SimError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|source| SimError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let seq = ATOMIC_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("save.json");
    let tmp_name = format!(".{file_name}.{}.{seq}.tmp", std::process::id());
    let tmp_path = path.with_file_name(tmp_name);

    let write_res = (|| -> Result<(), std::io::Error> {
        let mut file = fs::File::create(&tmp_path)?;
        std::io::Write::write_all(&mut file, content.as_bytes())?;
        file.sync_all()?;
        Ok(())
    })();
    if let Err(source) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(SimError::Io {
            path: tmp_path,
            source,
        });
    }

    if let Err(source) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(SimError::Io {
            path: path.to_path_buf(),
            source,
        });
    }
    Ok(())
}
