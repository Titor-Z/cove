//! 认证与 Token 相关 API。

use axum::{Json, extract::State};
use axum_extra::extract::cookie::CookieJar;
use serde::{Deserialize, Serialize};

use crate::{
    error::AppError,
    models::{TokenView, UserView},
    state::AppState,
    web::extractors::{CurrentUser, MaybeUser, removal_cookie, session_cookie},
};

/// 注册请求体。
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    /// 登录名。
    pub username: String,
    /// 明文口令。
    pub password: String,
    /// 邮箱，可选。
    pub email: Option<String>,
}

/// 登录请求体。
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    /// 登录名。
    pub username: String,
    /// 明文口令。
    pub password: String,
}

/// 认证响应体。
#[derive(Debug, Serialize)]
pub struct AuthResponse {
    /// 当前用户视图。
    pub user: UserView,
}

/// 创建 Token 请求体。
#[derive(Debug, Deserialize)]
pub struct CreateTokenRequest {
    /// Token 名称。
    pub name: String,
}

/// 创建 Token 响应体。
#[derive(Debug, Serialize)]
pub struct CreateTokenResponse {
    /// Token 元数据。
    pub token: TokenView,
    /// Token 明文，仅此一次返回。
    pub plain_text: String,
}

/// 注册新用户并自动登录。
pub async fn register(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<RegisterRequest>,
) -> Result<(CookieJar, Json<AuthResponse>), AppError> {
    let auth = state.auth.clone();
    let (user, session_id) =
        run_auth_task(move || auth.register(&payload.username, &payload.password, payload.email))
            .await?;

    let jar = jar.add(session_cookie(session_id, state.config.session_days));
    Ok((jar, Json(AuthResponse { user: user.view() })))
}

/// 登录并写入会话 Cookie。
pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<LoginRequest>,
) -> Result<(CookieJar, Json<AuthResponse>), AppError> {
    let auth = state.auth.clone();
    let (user, session_id) =
        run_auth_task(move || auth.login(&payload.username, &payload.password)).await?;

    let jar = jar.add(session_cookie(session_id, state.config.session_days));
    Ok((jar, Json(AuthResponse { user: user.view() })))
}

/// 注销当前会话并清除 Cookie。
pub async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(CookieJar, Json<serde_json::Value>), AppError> {
    if let Some(cookie) = jar.get(crate::config::SESSION_COOKIE) {
        state.auth.logout(cookie.value())?;
    }

    let jar = jar.add(removal_cookie());
    Ok((jar, Json(serde_json::json!({ "ok": true }))))
}

/// 获取当前登录用户。
pub async fn me(MaybeUser(user): MaybeUser) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "user": user.map(|user| user.view())
    }))
}

/// 列出当前用户的 Token。
pub async fn list_tokens(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<TokenView>>, AppError> {
    let tokens = state.auth.list_tokens(&user)?;
    Ok(Json(tokens.into_iter().map(|token| token.view()).collect()))
}

/// 创建新的个人访问 Token。
pub async fn create_token(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateTokenRequest>,
) -> Result<Json<CreateTokenResponse>, AppError> {
    let (token, plain_text) = state.auth.create_token(&user, &payload.name)?;
    Ok(Json(CreateTokenResponse {
        token: token.view(),
        plain_text,
    }))
}

/// 删除指定 Token。
pub async fn delete_token(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    axum::extract::Path(token_id): axum::extract::Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    state.auth.delete_token(&user, &token_id)?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

/// 在阻塞线程中执行口令哈希等 CPU 密集任务。
async fn run_auth_task<T, F>(task: F) -> Result<T, AppError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, AppError> + Send + 'static,
{
    tokio::task::spawn_blocking(task)
        .await
        .map_err(|error| AppError::Internal(format!("认证任务执行失败: {error}")))?
}
