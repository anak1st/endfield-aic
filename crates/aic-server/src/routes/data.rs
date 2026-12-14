//! 随包内置数据状态查询与覆盖恢复接口。
//!
//! 用于桌面端等“打包只读资源与本地可读写目录分离”的运行环境：
//! 将随包携带的默认数据（如内置蓝图，及后续其他预设数据）按同路径覆盖回 `data_dir`，
//! 同时保留用户额外自建或放在独立用户目录中的文件。

use std::fs;
use std::io;
use std::path::Path;
use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::error::ApiError;

/// 支持从随包资源恢复的数据作用域定义。
struct BundledScopeDef {
    id: &'static str,
    name: &'static str,
    rel_dir: &'static str,
    description: &'static str,
}

/// 当前支持的随包可恢复数据清单；新增其他内置数据时直接在此追加条目即可。
const BUNDLED_SCOPES: &[BundledScopeDef] = &[BundledScopeDef {
    id: "blueprints",
    name: "内置蓝图",
    rel_dir: "blueprints",
    description: "用随包携带的内置蓝图覆盖本地同名文件，不删除用户自建蓝图。",
}];

/// 单个随包数据作用域的可用状态。
#[derive(Debug, Serialize)]
pub struct BundledScopeStatus {
    /// 作用域标识（如 `blueprints`）。
    pub id: &'static str,
    /// 中文展示名称。
    pub name: &'static str,
    /// 恢复范围说明。
    pub description: &'static str,
    /// 当前随包源中是否存在该作用域目录。
    pub available: bool,
    /// 随包目录中的文件数量。
    pub file_count: usize,
}

/// 本地数据与随包资源状态响应。
#[derive(Debug, Serialize)]
pub struct BundledDataStatus {
    /// 是否配置了独立于 `data_dir` 的随包只读资源目录。
    pub has_bundled_source: bool,
    /// 各内置数据作用域的明细状态。
    pub scopes: Vec<BundledScopeStatus>,
}

/// 覆盖恢复请求体。
#[derive(Debug, Default, Deserialize)]
pub struct RestoreDataRequest {
    /// 指定需要恢复的作用域列表；为空时恢复全部可用作用域。
    #[serde(default)]
    pub scopes: Vec<String>,
}

/// 覆盖恢复结果响应。
#[derive(Debug, Serialize)]
pub struct RestoreDataResponse {
    /// 实际执行恢复的作用域标识列表。
    pub restored_scopes: Vec<&'static str>,
    /// 本次覆盖写入的文件总数。
    pub files_written: usize,
}

/// `GET /api/data/status`：查询随包资源可用状态与各作用域文件数。
pub async fn get_data_status(
    State(state): State<Arc<AppState>>,
) -> Result<Json<BundledDataStatus>, ApiError> {
    let status = tokio::task::spawn_blocking(move || {
        let bundled_root = state.distinct_bundled_dir();
        let has_bundled_source = bundled_root.is_some();
        let scopes = BUNDLED_SCOPES
            .iter()
            .map(|def| {
                let src_dir = bundled_root.map(|r| r.join(def.rel_dir));
                let file_count = src_dir
                    .as_deref()
                    .filter(|p| p.is_dir())
                    .map(count_files_recursive)
                    .transpose()
                    .ok()
                    .flatten()
                    .unwrap_or(0);
                let available = src_dir.as_deref().is_some_and(|p| p.is_dir()) && file_count > 0;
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
    })
    .await
    .map_err(|err| ApiError::Internal(format!("查询数据状态任务异常中断：{err}")))?;

    Ok(Json(status))
}

/// `POST /api/data/restore`：从随包资源目录覆盖恢复本地内置数据，并失效相关内存缓存。
pub async fn restore_bundled_data(
    State(state): State<Arc<AppState>>,
    payload: Option<Json<RestoreDataRequest>>,
) -> Result<Json<RestoreDataResponse>, ApiError> {
    let requested_scopes = payload.map(|p| p.0.scopes).unwrap_or_default();

    let response = tokio::task::spawn_blocking(move || {
        let bundled_root = state.distinct_bundled_dir().ok_or_else(|| {
            ApiError::BadRequest("当前运行环境未配置独立的随包资源目录，无需覆盖本地数据".into())
        })?;

        let selected: Vec<&BundledScopeDef> = if requested_scopes.is_empty() {
            BUNDLED_SCOPES
                .iter()
                .filter(|def| bundled_root.join(def.rel_dir).is_dir())
                .collect()
        } else {
            let mut list = Vec::with_capacity(requested_scopes.len());
            for id in &requested_scopes {
                let def = BUNDLED_SCOPES
                    .iter()
                    .find(|d| d.id == id)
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

        if selected.is_empty() {
            return Err(ApiError::NotFound(
                "随包资源目录中未找到可恢复的数据".into(),
            ));
        }

        let mut restored_scopes = Vec::with_capacity(selected.len());
        let mut files_written = 0usize;

        for def in selected {
            let src = bundled_root.join(def.rel_dir);
            let dst = state.data_dir.join(def.rel_dir);
            let count = copy_dir_overwrite(&src, &dst)
                .map_err(|err| ApiError::Internal(format!("恢复 {} 失败：{err}", def.name)))?;
            files_written += count;
            restored_scopes.push(def.id);
            if def.id == "blueprints" {
                state.blueprint_cache.clear();
            }
        }

        Ok(RestoreDataResponse {
            restored_scopes,
            files_written,
        })
    })
    .await
    .map_err(|err| ApiError::Internal(format!("覆盖恢复任务异常中断：{err}")))??;

    Ok(Json(response))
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

/// 递归复制目录并覆盖同名文件，保留目标目录中用户额外新增的文件。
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
            fs::copy(&src_path, &dst_path)?;
            written += 1;
        }
    }
    Ok(written)
}
