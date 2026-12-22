//! 统一 HTTP 接口错误类型与中文错误响应。

use aic_game::{BlueprintLibraryError, GameRuntimeError};
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// 接口错误响应体。
#[derive(Debug, Serialize)]
struct ErrorBody {
    /// 中文错误描述。
    error: String,
}

/// 服务端统一错误枚举。
#[derive(Debug)]
pub enum ApiError {
    /// 请求参数不合法（HTTP 400）。
    BadRequest(String),
    /// 拒绝访问（HTTP 403）。
    Forbidden(String),
    /// 目标资源不存在（HTTP 404）。
    NotFound(String),
    /// 内部读取或校验失败（HTTP 500）。
    Internal(String),
}

impl From<GameRuntimeError> for ApiError {
    fn from(err: GameRuntimeError) -> Self {
        match err {
            GameRuntimeError::InvalidInput(msg) => Self::BadRequest(msg),
            GameRuntimeError::NotFound(msg) => Self::NotFound(msg),
            GameRuntimeError::Storage(msg) => Self::Internal(msg),
        }
    }
}

impl From<BlueprintLibraryError> for ApiError {
    fn from(err: BlueprintLibraryError) -> Self {
        match err {
            BlueprintLibraryError::InvalidInput(msg) => Self::BadRequest(msg),
            BlueprintLibraryError::NotFound(msg) => Self::NotFound(msg),
            BlueprintLibraryError::Storage(msg) => Self::Internal(msg),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            Self::Forbidden(msg) => (StatusCode::FORBIDDEN, msg),
            Self::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            Self::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };
        (status, Json(ErrorBody { error: message })).into_response()
    }
}
