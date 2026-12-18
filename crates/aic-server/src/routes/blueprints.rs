//! 双来源平铺蓝图管理接口（`builtin` 只读 + `user` 可读写）。
//!
//! 蓝图本身不绑定任何地区或基地目录，列表统一平铺返回 `source`、`id`、`bounds` 与 `info.tags`；
//! 地区仅作为展示标签与可选 `requirements.intended` 建议信息存在。

use std::sync::{Arc, Mutex};

use aic_blueprint::Blueprint;
use aic_game::{
    BlueprintSource, BlueprintSummary, current_unix_ms, is_valid_file_id, validate_against_intended,
};
use aic_sim::{BaseFactory, ValidationReport, atomic_write_string};
use axum::Json;
use axum::extract::{Path, State};
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::error::ApiError;

/// 串行化用户蓝图写入与自动命名的进程内锁，避免同毫秒保存互相覆盖。
static BLUEPRINT_WRITE_LOCK: Mutex<()> = Mutex::new(());

/// 蓝图包围盒序列化结构。
#[derive(Debug, Clone, Copy, Serialize)]
pub struct BlueprintBoundsDto {
    /// 左上角最小 X 坐标。
    pub min_x: u16,
    /// 左上角最小 Y 坐标。
    pub min_y: u16,
    /// 包围盒宽度（格）。
    pub width: u16,
    /// 包围盒高度（格）。
    pub height: u16,
}

/// 单张蓝图完整详情响应（与具体地区存档解耦）。
#[derive(Debug, Serialize)]
pub struct BlueprintDetailResponse {
    /// 蓝图来源（`builtin` 或 `user`）。
    pub source: BlueprintSource,
    /// 蓝图文件唯一标识。
    pub id: String,
    /// 蓝图自身包围盒尺寸。
    pub bounds: BlueprintBoundsDto,
    /// 完整原生蓝图文档（`placement` + `info` + `requirements`）。
    pub blueprint: Blueprint,
    /// 展开后的工厂实体视图（包含建议协议核心与端口，仅供 2D 静态预览渲染）。
    pub preview_factory: BaseFactory,
    /// 若蓝图声明了建议适用基地（`requirements.intended`），附带在该基地规格下的参考静态校验报告。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validation: Option<ValidationReport>,
}

/// `POST /api/blueprints/user` 保存用户蓝图请求体。
#[derive(Debug, Deserialize)]
pub struct SaveUserBlueprintRequest {
    /// 可选目标文件 ID（省略时按时间戳自动生成；覆盖已有用户蓝图时传入原 ID）。
    #[serde(default)]
    pub id: Option<String>,
    /// 完整蓝图文档。
    pub blueprint: Blueprint,
}

/// `DELETE /api/blueprints/user/{id}` 响应体。
#[derive(Debug, Serialize)]
pub struct DeleteBlueprintResponse {
    /// 已删除的用户蓝图标识。
    pub deleted_id: String,
}

/// `GET /api/blueprints`：平铺列出 `blueprints/builtin/` 与 `blueprints/user/` 下的全部蓝图摘要。
pub async fn list_blueprints(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<BlueprintSummary>>, ApiError> {
    let _read_guard = state.builtin_data_lock.read().await;
    let task_state = Arc::clone(&state);
    let list = tokio::task::spawn_blocking(move || -> Result<Vec<BlueprintSummary>, ApiError> {
        let state = task_state;
        let builtin = state
            .blueprint_cache()
            .list_source(BlueprintSource::Builtin, &state.builtin_blueprints_dir())
            .map_err(ApiError::Internal)?;
        let user = state
            .blueprint_cache()
            .list_source(BlueprintSource::User, &state.user_blueprints_dir())
            .map_err(ApiError::Internal)?;

        let mut merged = Vec::with_capacity(builtin.len() + user.len());
        merged.extend(user.iter().cloned());
        merged.extend(builtin.iter().cloned());
        Ok(merged)
    })
    .await
    .map_err(|err| ApiError::Internal(format!("蓝图扫描任务异常中断：{err}")))??;

    Ok(Json(list))
}

/// `GET /api/blueprints/{source}/{id}`：读取单张蓝图的完整结构与预览视图。
pub async fn get_blueprint_detail(
    State(state): State<Arc<AppState>>,
    Path((source_slug, id)): Path<(String, String)>,
) -> Result<Json<BlueprintDetailResponse>, ApiError> {
    let source = BlueprintSource::from_slug(&source_slug)
        .ok_or_else(|| ApiError::BadRequest(format!("未知蓝图来源：{source_slug}")))?;
    if !is_valid_file_id(&id) {
        return Err(ApiError::BadRequest(format!("非法的蓝图标识：{id}")));
    }

    let _read_guard = if source == BlueprintSource::Builtin {
        Some(state.builtin_data_lock.read().await)
    } else {
        None
    };
    let task_state = Arc::clone(&state);
    let detail =
        tokio::task::spawn_blocking(move || -> Result<BlueprintDetailResponse, ApiError> {
            let state = task_state;
            let dir = match source {
                BlueprintSource::Builtin => state.builtin_blueprints_dir(),
                BlueprintSource::User => state.user_blueprints_dir(),
            };
            let path = dir.join(format!("{id}.json"));
            if !path.is_file() {
                return Err(ApiError::NotFound(format!(
                    "未找到蓝图：{}/{id}",
                    source.as_str()
                )));
            }

            let blueprint = Blueprint::from_file(&path)
                .map_err(|err| ApiError::Internal(format!("解析蓝图失败：{err}")))?;
            let bounds = blueprint.bounds();
            let preview_factory = blueprint
                .to_test_factory()
                .map_err(|err| ApiError::Internal(format!("展开蓝图预览失败：{err}")))?;
            let validation = validate_against_intended(&blueprint);

            Ok(BlueprintDetailResponse {
                source,
                id,
                bounds: BlueprintBoundsDto {
                    min_x: bounds.min_x,
                    min_y: bounds.min_y,
                    width: bounds.width,
                    height: bounds.height,
                },
                blueprint,
                preview_factory,
                validation,
            })
        })
        .await
        .map_err(|err| ApiError::Internal(format!("读取蓝图任务异常中断：{err}")))??;

    Ok(Json(detail))
}

/// `POST /api/blueprints/user`：校验并原子保存一张用户蓝图到 `blueprints/user/`。
pub async fn save_user_blueprint(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SaveUserBlueprintRequest>,
) -> Result<Json<BlueprintSummary>, ApiError> {
    req.blueprint
        .validate_structure()
        .map_err(|err| ApiError::BadRequest(format!("蓝图结构不合法：{err}")))?;

    let requested_id = match req.id {
        Some(raw) => {
            if !is_valid_file_id(&raw) {
                return Err(ApiError::BadRequest(format!("非法的蓝图标识：{raw}")));
            }
            Some(raw)
        }
        None => None,
    };
    let blueprint = req.blueprint;

    let summary = tokio::task::spawn_blocking(move || -> Result<BlueprintSummary, ApiError> {
        let _guard = BLUEPRINT_WRITE_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let dir = state.user_blueprints_dir();
        let id = requested_id.unwrap_or_else(|| unique_automatic_id(&dir, current_unix_ms()));
        let path = dir.join(format!("{id}.json"));
        let content = blueprint
            .to_json_pretty(&path)
            .map_err(|err| ApiError::Internal(format!("序列化蓝图失败：{err}")))?;
        atomic_write_string(&path, &content)
            .map_err(|err| ApiError::Internal(format!("写入用户蓝图失败：{err}")))?;
        state.blueprint_cache().clear();

        let bounds = blueprint.bounds();
        Ok(BlueprintSummary {
            source: BlueprintSource::User,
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
        })
    })
    .await
    .map_err(|err| ApiError::Internal(format!("保存用户蓝图任务异常中断：{err}")))??;

    Ok(Json(summary))
}

/// 为未指定 ID 的用户蓝图生成不与现有文件碰撞的名称。
///
/// 调用方必须持有 [`BLUEPRINT_WRITE_LOCK`]，保证从检查到写入之间没有同进程的并发保存。
fn unique_automatic_id(dir: &std::path::Path, now_ms: u64) -> String {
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

/// `DELETE /api/blueprints/user/{id}`：删除一张用户自建蓝图（内置蓝图只读不可删除）。
pub async fn delete_user_blueprint(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<DeleteBlueprintResponse>, ApiError> {
    if !is_valid_file_id(&id) {
        return Err(ApiError::BadRequest(format!("非法的蓝图标识：{id}")));
    }
    let id_bg = id.clone();
    tokio::task::spawn_blocking(move || -> Result<(), ApiError> {
        let path = state.user_blueprints_dir().join(format!("{id_bg}.json"));
        if !path.is_file() {
            return Err(ApiError::NotFound(format!("未找到用户蓝图：{id_bg}")));
        }
        std::fs::remove_file(&path)
            .map_err(|err| ApiError::Internal(format!("删除用户蓝图失败：{err}")))?;
        state.blueprint_cache().clear();
        Ok(())
    })
    .await
    .map_err(|err| ApiError::Internal(format!("删除用户蓝图任务异常中断：{err}")))??;

    Ok(Json(DeleteBlueprintResponse { deleted_id: id }))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::unique_automatic_id;

    /// 校验自动蓝图 ID 遇到同毫秒已有文件时继续递增避让。
    #[test]
    fn automatic_blueprint_id_skips_existing_same_millisecond_files() {
        let dir = std::env::temp_dir().join(format!(
            "aic-blueprint-id-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |duration| duration.as_nanos())
        ));
        fs::create_dir_all(&dir).expect("创建临时蓝图目录失败");

        let first = unique_automatic_id(&dir, 1_800_000_000_000);
        assert_eq!(first, "bp_1800000000000");
        fs::write(dir.join(format!("{first}.json")), "{}").expect("写入占位蓝图失败");

        let second = unique_automatic_id(&dir, 1_800_000_000_000);
        assert_eq!(second, "bp_1800000000000_1");
        assert_ne!(first, second);

        let _ = fs::remove_dir_all(&dir);
    }
}
