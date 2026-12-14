//! 静态产线规划计算接口（`POST /api/plan`）。
//!
//! 直接复用 `aic-planner` 求解器返回稳态流量、多树视图、完整依赖图、BOM、功耗与地区资源配额。

use aic_planner::{PlanRequest, PlanResult, plan};
use axum::Json;

use crate::error::ApiError;

/// `POST /api/plan`：按请求目标、地区约束与配方覆盖求解静态稳态产线。
pub async fn run_plan(Json(req): Json<PlanRequest>) -> Result<Json<PlanResult>, ApiError> {
    let result = tokio::task::spawn_blocking(move || plan(&req))
        .await
        .map_err(|err| ApiError::Internal(format!("产线规划任务异常中断：{err}")))?
        .map_err(|err| ApiError::BadRequest(err.to_string()))?;
    Ok(Json(result))
}
