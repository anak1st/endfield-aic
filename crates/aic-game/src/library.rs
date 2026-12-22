//! 蓝图平铺目录指纹缓存、用户蓝图读写管理与地区种子装配。
//!
//! 蓝图按来源只分为 `blueprints/builtin/`（只读内置）与 `blueprints/user/`（用户可读写）两个扁平目录，
//! 不按地区拆分目录层级；单张蓝图损坏时独立隔离降级，不影响其余健康蓝图。

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;

use aic_blueprint::{
    Blueprint, BlueprintBounds, BlueprintInfo, BlueprintScope, load_region_from_dir,
};
use aic_data::{CATALOG, RegionId};
use aic_sim::{BaseFactory, RegionSave, ValidationReport, atomic_write_string};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::file_id::is_valid_file_id;
use crate::saves::current_unix_ms;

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

impl BlueprintSummary {
    /// 从已通过校验的蓝图对象构造列表摘要。
    pub fn from_blueprint(source: BlueprintSource, id: String, blueprint: Blueprint) -> Self {
        let bounds = blueprint.bounds();
        Self {
            source,
            id,
            width: bounds.width,
            height: bounds.height,
            building_count: blueprint.placement.buildings.len(),
            belt_segments: blueprint.placement.belts.len(),
            pipe_segments: blueprint.placement.pipes.len(),
            valid: true,
            info: blueprint.info,
            intended: blueprint.requirements.intended,
            has_core_suggestion: blueprint.requirements.core.is_some(),
            error: None,
        }
    }
}

/// 单张蓝图的完整详情（含预览工厂与参考静态校验报告）。
#[derive(Debug, Serialize)]
pub struct BlueprintDetail {
    /// 蓝图来源（`builtin` 或 `user`）。
    pub source: BlueprintSource,
    /// 蓝图文件唯一标识。
    pub id: String,
    /// 蓝图自身包围盒尺寸。
    pub bounds: BlueprintBounds,
    /// 完整原生蓝图文档（`placement` + `info` + `requirements`）。
    pub blueprint: Blueprint,
    /// 展开后的工厂实体视图（包含建议协议核心与端口，仅供 2D 静态预览渲染）。
    pub preview_factory: BaseFactory,
    /// 若蓝图声明了建议适用基地（`requirements.intended`），附带在该基地规格下的参考静态校验报告。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validation: Option<ValidationReport>,
}

/// 蓝图库读写错误分类。
#[derive(Debug, Error)]
pub enum BlueprintLibraryError {
    /// 蓝图标识或结构不合法。
    #[error("{0}")]
    InvalidInput(String),
    /// 目标蓝图文件不存在。
    #[error("{0}")]
    NotFound(String),
    /// 磁盘读取、写入或解析失败。
    #[error("{0}")]
    Storage(String),
}

/// 缓存的单目录平铺蓝图列表快照。
#[derive(Debug, Clone)]
struct CachedSourceList {
    rev: String,
    entries: Arc<Vec<BlueprintSummary>>,
}

/// 进程内蓝图库管理与列表摘要缓存。
///
/// 使用实例级互斥锁串行化缓存访问与用户蓝图写入，避免全局静态锁污染与并发写冲突。
#[derive(Debug, Default)]
pub struct BlueprintCache {
    lists: Mutex<HashMap<(BlueprintSource, PathBuf), CachedSourceList>>,
    user_write_lock: Mutex<()>,
}

impl BlueprintCache {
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
        if let Some(hit) = self
            .lists
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(&cache_key)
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
            if !is_valid_file_id(stem) {
                continue;
            }
            match Blueprint::from_file(&path) {
                Ok(bp) => out.push(BlueprintSummary::from_blueprint(
                    source,
                    stem.to_string(),
                    bp,
                )),
                Err(err) => out.push(BlueprintSummary {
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
                }),
            }
        }

        let entries = Arc::new(out);
        self.lists
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .insert(
                cache_key,
                CachedSourceList {
                    rev,
                    entries: Arc::clone(&entries),
                },
            );
        Ok(entries)
    }

    /// 读取单张蓝图的完整结构、预览工厂与参考静态校验报告。
    pub fn load_detail(
        &self,
        source: BlueprintSource,
        dir: &Path,
        id: &str,
    ) -> Result<BlueprintDetail, BlueprintLibraryError> {
        if !is_valid_file_id(id) {
            return Err(BlueprintLibraryError::InvalidInput(format!(
                "非法的蓝图标识：{id}"
            )));
        }
        let path = dir.join(format!("{id}.json"));
        if !path.is_file() {
            return Err(BlueprintLibraryError::NotFound(format!(
                "未找到蓝图：{}/{id}",
                source.as_str()
            )));
        }
        let blueprint = Blueprint::from_file(&path)
            .map_err(|err| BlueprintLibraryError::Storage(format!("解析蓝图失败：{err}")))?;
        let bounds = blueprint.bounds();
        let preview_factory = blueprint
            .to_factory_with_requirements()
            .map_err(|err| BlueprintLibraryError::Storage(format!("展开蓝图预览失败：{err}")))?;
        let validation = validate_against_intended(&blueprint);
        Ok(BlueprintDetail {
            source,
            id: id.to_string(),
            bounds,
            blueprint,
            preview_factory,
            validation,
        })
    }

    /// 校验并原子保存一张用户蓝图到指定目录，自动失效目录缓存。
    pub fn save_user_blueprint(
        &self,
        user_dir: &Path,
        requested_id: Option<String>,
        blueprint: Blueprint,
    ) -> Result<BlueprintSummary, BlueprintLibraryError> {
        blueprint
            .validate_structure()
            .map_err(|err| BlueprintLibraryError::InvalidInput(format!("蓝图结构不合法：{err}")))?;
        if let Some(raw) = requested_id.as_deref()
            && !is_valid_file_id(raw)
        {
            return Err(BlueprintLibraryError::InvalidInput(format!(
                "非法的蓝图标识：{raw}"
            )));
        }

        let _guard = self
            .user_write_lock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let id = requested_id.unwrap_or_else(|| unique_automatic_id(user_dir, current_unix_ms()));
        let path = user_dir.join(format!("{id}.json"));
        let content = blueprint
            .to_json_pretty(&path)
            .map_err(|err| BlueprintLibraryError::Storage(format!("序列化蓝图失败：{err}")))?;
        atomic_write_string(&path, &content)
            .map_err(|err| BlueprintLibraryError::Storage(format!("写入用户蓝图失败：{err}")))?;
        self.clear();
        Ok(BlueprintSummary::from_blueprint(
            BlueprintSource::User,
            id,
            blueprint,
        ))
    }

    /// 删除一张用户蓝图并失效目录缓存。
    pub fn delete_user_blueprint(
        &self,
        user_dir: &Path,
        id: &str,
    ) -> Result<(), BlueprintLibraryError> {
        if !is_valid_file_id(id) {
            return Err(BlueprintLibraryError::InvalidInput(format!(
                "非法的蓝图标识：{id}"
            )));
        }
        let _guard = self
            .user_write_lock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let path = user_dir.join(format!("{id}.json"));
        if !path.is_file() {
            return Err(BlueprintLibraryError::NotFound(format!(
                "未找到用户蓝图：{id}"
            )));
        }
        fs::remove_file(&path)
            .map_err(|err| BlueprintLibraryError::Storage(format!("删除用户蓝图失败：{err}")))?;
        self.clear();
        Ok(())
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
        self.lists
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clear();
    }
}

/// 为未指定 ID 的用户蓝图生成不与现有文件碰撞的名称。
fn unique_automatic_id(dir: &Path, now_ms: u64) -> String {
    for suffix in 0u64.. {
        let id = if suffix == 0 {
            format!("bp_{now_ms}")
        } else {
            format!("bp_{now_ms}_{suffix}")
        };
        if !dir.join(format!("{id}.json")).exists() {
            return id;
        }
    }
    unreachable!("u64 序号范围内必然能找到未占用的蓝图 ID")
}

/// 若蓝图声明了合法的 `requirements.intended` 基地，则在对应基地规格上运行一次参考静态校验。
pub fn validate_against_intended(bp: &Blueprint) -> Option<ValidationReport> {
    let scope = bp.requirements.intended.as_ref()?;
    let region = RegionId::from_slug(&scope.region)?;
    let base = CATALOG.base(region, &scope.zone)?;
    let factory = bp.to_factory_with_requirements().ok()?;
    aic_sim::validate_factory(base, &factory).ok()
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

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::unique_automatic_id;

    /// 测试用临时目录守卫：离开作用域时自动删除整个目录。
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "aic-blueprint-id-{tag}-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |duration| duration.as_nanos())
            ));
            fs::create_dir_all(&path).expect("创建临时蓝图目录失败");
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// 校验自动蓝图 ID 遇到同毫秒已有文件时继续递增避让。
    #[test]
    fn automatic_blueprint_id_skips_existing_same_millisecond_files() {
        let dir = TempDir::new("same-ms");

        let first = unique_automatic_id(&dir.0, 1_800_000_000_000);
        assert_eq!(first, "bp_1800000000000");
        fs::write(dir.0.join(format!("{first}.json")), "{}").expect("写入占位蓝图失败");

        let second = unique_automatic_id(&dir.0, 1_800_000_000_000);
        assert_eq!(second, "bp_1800000000000_1");
        assert_ne!(first, second);
    }
}
