//! 蓝图平铺目录指纹缓存与地区种子装配辅助。
//!
//! 蓝图按来源只分为 `blueprints/builtin/`（只读内置）与 `blueprints/user/`（用户可读写）两个扁平目录，
//! 不按地区拆分目录层级；单张蓝图损坏时独立隔离降级，不影响其余健康蓝图。

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::UNIX_EPOCH;

use aic_blueprint::{Blueprint, BlueprintInfo, BlueprintScope, load_region_from_dir};
use aic_data::{CATALOG, RegionId};
use aic_sim::{RegionSave, ValidationReport};
use serde::{Deserialize, Serialize};

/// 蓝图来源分类：严格区分只读内置蓝图与用户自建蓝图。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlueprintSource {
    /// 软件内置蓝图（只读预设）。
    Builtin,
    /// 用户自建或导入的蓝图（可读写删除）。
    User,
}

impl BlueprintSource {
    /// 从路径参数解析蓝图来源。
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "builtin" => Some(Self::Builtin),
            "user" => Some(Self::User),
            _ => None,
        }
    }

    /// 返回目录与接口使用的短标识。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Builtin => "builtin",
            Self::User => "user",
        }
    }
}

/// 单张蓝图的平铺列表摘要（支持单文件损坏隔离）。
#[derive(Debug, Clone, Serialize)]
pub struct BlueprintSummary {
    /// 蓝图来源（`builtin` 或 `user`）。
    pub source: BlueprintSource,
    /// 蓝图文件唯一标识（不含 `.json` 后缀）。
    pub id: String,
    /// 蓝图最小包围盒宽度（格）。
    pub width: u16,
    /// 蓝图最小包围盒高度（格）。
    pub height: u16,
    /// 可建造建筑与物流件总数。
    pub building_count: usize,
    /// 地面传送带折线段数。
    pub belt_segments: usize,
    /// 高架管道折线段数。
    pub pipe_segments: usize,
    /// 结构校验是否合法（单文件损坏时为 `false`）。
    pub valid: bool,
    /// 展示信息（名称、图标、描述、作者、标签；地区统一作为标签收录在 `tags` 中）。
    #[serde(default, skip_serializing_if = "BlueprintInfo::is_empty")]
    pub info: BlueprintInfo,
    /// 可选的建议适用地区与基地（仅作参考，不限制跨区使用）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intended: Option<BlueprintScope>,
    /// 是否包含建议协议核心定位配置。
    pub has_core_suggestion: bool,
    /// 单文件损坏时的中文错误描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// 缓存的单目录平铺蓝图列表快照。
#[derive(Debug, Clone)]
struct CachedSourceList {
    rev: String,
    entries: Arc<Vec<BlueprintSummary>>,
}

/// 进程内蓝图列表摘要缓存（按来源目录修改指纹自动失效；单张蓝图详情与校验按需读取计算）。
#[derive(Debug, Default)]
pub struct BlueprintCache {
    lists: RwLock<HashMap<(BlueprintSource, PathBuf), CachedSourceList>>,
}

impl BlueprintCache {
    /// 校验蓝图文件 ID 是否安全（仅允许 `1..=64` 位 ASCII 小写字母、数字、`-` 与 `_`）。
    pub fn is_valid_id(id: &str) -> bool {
        !id.is_empty()
            && id.len() <= 64
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
    }

    /// 扫描指定来源的扁平蓝图目录并返回列表摘要（单文件损坏隔离，按目录指纹缓存）。
    pub fn list_source(
        &self,
        source: BlueprintSource,
        dir: &Path,
    ) -> Result<Arc<Vec<BlueprintSummary>>, String> {
        if !dir.is_dir() {
            return Ok(Arc::new(Vec::new()));
        }
        let rev = compute_dir_rev(dir)?;
        let cache_key = (source, dir.to_path_buf());
        if let Ok(guard) = self.lists.read()
            && let Some(hit) = guard.get(&cache_key)
            && hit.rev == rev
        {
            return Ok(Arc::clone(&hit.entries));
        }

        let mut files: Vec<PathBuf> = fs::read_dir(dir)
            .map_err(|err| format!("读取蓝图目录失败：{err}"))?
            .filter_map(|e| e.ok().map(|item| item.path()))
            .filter(|p| p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("json"))
            .collect();
        files.sort();

        let mut out = Vec::with_capacity(files.len());
        for path in files {
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if !Self::is_valid_id(stem) {
                continue;
            }
            match Blueprint::from_file(&path) {
                Ok(bp) => {
                    let bounds = bp.bounds();
                    out.push(BlueprintSummary {
                        source,
                        id: stem.to_string(),
                        width: bounds.width,
                        height: bounds.height,
                        building_count: bp.placement.buildings.len(),
                        belt_segments: bp.placement.belts.len(),
                        pipe_segments: bp.placement.pipes.len(),
                        valid: true,
                        info: bp.info,
                        intended: bp.requirements.intended,
                        has_core_suggestion: bp.requirements.core.is_some(),
                        error: None,
                    });
                }
                Err(err) => {
                    out.push(BlueprintSummary {
                        source,
                        id: stem.to_string(),
                        width: 0,
                        height: 0,
                        building_count: 0,
                        belt_segments: 0,
                        pipe_segments: 0,
                        valid: false,
                        info: BlueprintInfo::default(),
                        intended: None,
                        has_core_suggestion: false,
                        error: Some(err.to_string()),
                    });
                }
            }
        }

        let entries = Arc::new(out);
        if let Ok(mut guard) = self.lists.write() {
            guard.insert(
                cache_key,
                CachedSourceList {
                    rev,
                    entries: Arc::clone(&entries),
                },
            );
        }
        Ok(entries)
    }

    /// 从扁平内置蓝图目录按 `requirements.intended` 装配指定地区的完整种子初始存档（供新游戏蓝图开局使用）。
    ///
    /// 该地区全部工业基地都会进入存档；缺少蓝图覆盖的基地保留默认协议核心。
    pub fn load_region_seed(
        &self,
        region: RegionId,
        builtin_dir: &Path,
    ) -> Result<RegionSave, String> {
        let loaded = load_region_from_dir(builtin_dir, region).map_err(|err| {
            format!(
                "加载地区 {} 内置蓝图失败：{err}",
                CATALOG.region(region).name
            )
        })?;
        loaded.to_complete_save().map_err(|err| {
            format!(
                "装配地区 {} 蓝图存档失败：{err}",
                CATALOG.region(region).name
            )
        })
    }

    /// 清空进程内全部蓝图缓存（覆盖恢复或用户蓝图增删后调用）。
    pub fn clear(&self) {
        if let Ok(mut guard) = self.lists.write() {
            guard.clear();
        }
    }
}

/// 若蓝图声明了合法的 `requirements.intended` 基地，则在对应基地规格上运行一次参考静态校验。
pub fn validate_against_intended(bp: &Blueprint) -> Option<ValidationReport> {
    let scope = bp.requirements.intended.as_ref()?;
    let region = RegionId::from_slug(&scope.region)?;
    let base = CATALOG.base(region, &scope.zone)?;
    let factory = bp.to_test_factory().ok()?;
    aic_sim::factory_validate(base, &factory).ok()
}

/// 按目录下全部 `.json` 文件的名称、字节数与修改时间戳计算稳定版本指纹（FNV-1a 64 位）。
fn compute_dir_rev(dir: &Path) -> Result<String, String> {
    let entries = fs::read_dir(dir).map_err(|err| format!("读取蓝图目录失败：{err}"))?;
    let mut files: Vec<(String, u64, u128)> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|err| format!("扫描蓝图目录项失败：{err}"))?;
        let path = entry.path();
        if !path.is_file() || path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let meta = entry
            .metadata()
            .map_err(|err| format!("读取蓝图文件元数据失败：{err}"))?;
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos());
        files.push((name, meta.len(), modified));
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut hash: u64 = 0xcbf29ce484222325;
    for (name, len, modified) in files {
        for byte in name.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        for byte in len.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        for byte in modified.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    Ok(format!("{hash:016x}"))
}
