//! 统一错误类型与 HTTP 错误响应。
//!
//! 所有领域错误最终都收敛为 [`AppError`]，由 axum 的 [`IntoResponse`] 实现
//! 输出统一结构的 JSON，避免每个处理器重复拼装响应。

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

/// 应用统一错误。
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// 请求参数不合法。
    #[error("请求参数错误: {0}")]
    BadRequest(String),
    /// 未提供有效身份凭证。
    #[error("未认证")]
    Unauthorized,
    /// 已认证但无权限执行该操作。
    #[error("无权限执行该操作")]
    Forbidden,
    /// 账号已被管理员禁用。
    #[error("账号已被禁用")]
    AccountDisabled,
    /// 站点已关闭注册。
    #[error("站点已关闭注册")]
    RegistrationClosed,
    /// 目标资源不存在。
    #[error("资源不存在: {0}")]
    NotFound(String),
    /// 资源冲突，例如用户名或仓库名重复。
    #[error("资源冲突: {0}")]
    Conflict(String),
    /// 服务内部错误。
    #[error("服务内部错误: {0}")]
    Internal(String),
}

impl AppError {
    /// 映射错误对应的 HTTP 状态码。
    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::AccountDisabled => StatusCode::FORBIDDEN,
            Self::RegistrationClosed => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// 映射错误对应的稳定机器码，前端可据此做分支处理。
    pub fn error_code(&self) -> &'static str {
        match self {
            Self::BadRequest(_) => "bad_request",
            Self::Unauthorized => "unauthorized",
            Self::Forbidden => "forbidden",
            Self::AccountDisabled => "account_disabled",
            Self::RegistrationClosed => "registration_closed",
            Self::NotFound(_) => "not_found",
            Self::Conflict(_) => "conflict",
            Self::Internal(_) => "internal_error",
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        let body = Json(json!({
            "error": {
                "code": self.error_code(),
                "message": self.to_string(),
            }
        }));

        // 未认证时补充 WWW-Authenticate，便于 git 客户端重新弹出凭证输入。
        match self {
            Self::Unauthorized => (
                status,
                [("WWW-Authenticate", "Basic realm=\"forge\"")],
                body,
            )
                .into_response(),
            _ => (status, body).into_response(),
        }
    }
}

impl From<nodblite::DatabaseError> for AppError {
    fn from(error: nodblite::DatabaseError) -> Self {
        Self::Internal(format!("数据库错误: {error}"))
    }
}

impl From<serde_json::Error> for AppError {
    fn from(error: serde_json::Error) -> Self {
        Self::Internal(format!("JSON 序列化错误: {error}"))
    }
}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> Self {
        Self::Internal(format!("文件系统错误: {error}"))
    }
}

impl From<nodblite::DocumentError> for AppError {
    fn from(error: nodblite::DocumentError) -> Self {
        Self::Internal(format!("文档错误: {error}"))
    }
}
