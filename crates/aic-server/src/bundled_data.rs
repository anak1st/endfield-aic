//! 随包只读内置数据的状态检查、启动同步与按作用域覆盖恢复。
//!
//! 桌面端在每次启动及用户手动触发恢复时，直接将随包内置目录覆盖写入 `data_dir`，
//! 不做文件差异比对；用户自建数据位于独立目录，不受覆盖影响。

use std::fs;
use std::io;
use std::path::Path;

use aic_game::atomic_write_string;
use serde::Serialize;

use crate::error::ApiError;

/// 支持从随包资源直接覆盖同步的数据作用域定义。
struct BundledScopeDef {
    id: &'static str,
    name: &'static str,
    rel_dir: &'static str,
    description: &'static str,
}

/// 当前随包内置数据清单；后续新增内置数据时直接在此追加条目。
const BUNDLED_SCOPES: &[BundledScopeDef] = &[BundledScopeDef {
    id: "blueprints",
    name: "内置蓝图",
    rel_dir: "blueprints/builtin",
    description: "用随包携带的内置蓝图覆盖本地 blueprints/builtin，不改动 blueprints/user。",
}];

/// 单个随包数据作用域的状态。
#[derive(Debug, Serialize)]
pub struct BundledScopeStatus {
    /// 作用域标识（如 `blueprints`）。
    pub id: &'static str,
    /// 中文展示名称。
    pub name: &'static str,
    /// 恢复范围说明。
    pub description: &'static str,
    /// 随包目录中是否包含该作用域。
    pub available: bool,
    /// 随包目录中的文件数量。
    pub file_count: usize,
}

/// 本地数据与随包资源状态响应。
#[derive(Debug, Serialize)]
pub struct BundledDataStatus {
    /// 是否配置了独立于 `data_dir` 的随包资源目录。
    pub has_bundled_source: bool,
    /// 各内置数据作用域状态。
    pub scopes: Vec<BundledScopeStatus>,
}

/// 覆盖恢复结果响应。
#[derive(Debug, Serialize)]
pub struct RestoreDataResponse {
    /// 实际执行覆盖的作用域列表。
    pub restored_scopes: Vec<&'static str>,
    /// 本次覆盖写入的文件总数。
    pub files_written: usize,
    /// 当前是否直接运行在源数据目录上（无需文件自覆盖，仅刷新缓存）。
    pub direct_source: bool,
}

/// 判断两个目录路径在规范化后是否指向同一位置。
pub fn same_dir(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => a == b,
    }
}

/// 将随包目录中的全部内置数据直接覆盖写入 `data_dir`（不做存在性或差异比对）。
pub fn sync_bundled_to_data_dir(bundled_dir: &Path, data_dir: &Path) -> io::Result<usize> {
    if same_dir(bundled_dir, data_dir) {
        return Ok(0);
    }
    let mut written = 0usize;
    for def in BUNDLED_SCOPES {
        let src = bundled_dir.join(def.rel_dir);
        if src.is_dir() {
            let dst = data_dir.join(def.rel_dir);
            written += copy_dir_overwrite(&src, &dst)?;
        }
    }
    Ok(written)
}

/// 扫描随包目录并返回全部内置数据作用域的可用状态与文件数。
pub fn inspect_bundled_status(bundled_root: Option<&Path>) -> BundledDataStatus {
    let has_bundled_source = bundled_root.is_some();
    let scopes = BUNDLED_SCOPES
        .iter()
        .map(|def| {
            let src_dir = bundled_root.map(|root| root.join(def.rel_dir));
            let file_count = src_dir
                .as_deref()
                .filter(|path| path.is_dir())
                .map(count_files_recursive)
                .transpose()
                .ok()
                .flatten()
                .unwrap_or(0);
            let available = src_dir.as_deref().is_some_and(|path| path.is_dir()) && file_count > 0;
            BundledScopeStatus {
                id: def.id,
                name: def.name,
                description: def.description,
                available,
                file_count,
            }
        })
        .collect();
    BundledDataStatus {
        has_bundled_source,
        scopes,
    }
}

/// 按请求作用域列表将随包内置数据覆盖写入 `data_dir`；直读源目录时返回 `direct_source = true`。
pub fn restore_bundled_scopes(
    bundled_root: Option<&Path>,
    data_dir: &Path,
    requested_scopes: &[String],
) -> Result<RestoreDataResponse, ApiError> {
    for id in requested_scopes {
        if !BUNDLED_SCOPES.iter().any(|def| def.id == id) {
            return Err(ApiError::BadRequest(format!("未知的数据作用域：{id}")));
        }
    }

    let Some(bundled_root) = bundled_root else {
        return Ok(RestoreDataResponse {
            restored_scopes: Vec::new(),
            files_written: 0,
            direct_source: true,
        });
    };

    let selected: Vec<&BundledScopeDef> = if requested_scopes.is_empty() {
        BUNDLED_SCOPES
            .iter()
            .filter(|def| bundled_root.join(def.rel_dir).is_dir())
            .collect()
    } else {
        let mut list = Vec::with_capacity(requested_scopes.len());
        for id in requested_scopes {
            let def = BUNDLED_SCOPES
                .iter()
                .find(|def| def.id == id)
                .ok_or_else(|| ApiError::BadRequest(format!("未知的数据作用域：{id}")))?;
            if !bundled_root.join(def.rel_dir).is_dir() {
                return Err(ApiError::NotFound(format!(
                    "随包资源中未包含 {}（{}）",
                    def.name, def.id
                )));
            }
            if !list
                .iter()
                .any(|existing: &&BundledScopeDef| existing.id == def.id)
            {
                list.push(def);
            }
        }
        list
    };

    let mut restored_scopes = Vec::with_capacity(selected.len());
    let mut files_written = 0usize;
    for def in selected {
        let src = bundled_root.join(def.rel_dir);
        let dst = data_dir.join(def.rel_dir);
        let count = copy_dir_overwrite(&src, &dst)
            .map_err(|err| ApiError::Internal(format!("覆盖 {} 失败：{err}", def.name)))?;
        files_written += count;
        restored_scopes.push(def.id);
    }

    Ok(RestoreDataResponse {
        restored_scopes,
        files_written,
        direct_source: false,
    })
}

fn count_files_recursive(dir: &Path) -> io::Result<usize> {
    let mut total = 0usize;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            total += count_files_recursive(&path)?;
        } else if path.is_file() {
            total += 1;
        }
    }
    Ok(total)
}

/// 递归复制目录并原子覆盖同名文件，保留目标目录中用户额外新增的文件。
fn copy_dir_overwrite(src: &Path, dst: &Path) -> io::Result<usize> {
    fs::create_dir_all(dst)?;
    let mut written = 0usize;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            written += copy_dir_overwrite(&src_path, &dst_path)?;
        } else if src_path.is_file() {
            let content = fs::read_to_string(&src_path)?;
            atomic_write_string(&dst_path, &content).map_err(|err| {
                io::Error::other(format!("原子写入 {} 失败：{err}", dst_path.display()))
            })?;
            written += 1;
        }
    }
    Ok(written)
}
