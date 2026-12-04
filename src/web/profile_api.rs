//! 站点元信息、用户头像与个人资料 API。

use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Deserialize;

use crate::{
    error::AppError,
    models::{AvatarUpdate, MetaView, SshKeyView, Theme, UserEmailView, UserView},
    state::AppState,
    web::extractors::CurrentUser,
};

/// 主题更新请求体。
#[derive(Debug, Deserialize)]
pub struct ThemeUpdate {
    /// 目标主题。
    pub theme: Theme,
}

/// 新增 SSH 公钥请求体。
#[derive(Debug, Deserialize)]
pub struct SshKeyCreate {
    /// 公钥名称。
    pub name: String,
    /// OpenSSH 公钥文本。
    pub public_key: String,
}

/// 新增提交邮箱请求体。
#[derive(Debug, Deserialize)]
pub struct EmailCreate {
    /// 邮箱地址。
    pub email: String,
}

/// 邮箱更新请求体，当前仅支持设为主邮箱。
#[derive(Debug, Deserialize)]
pub struct EmailUpdate {
    /// 是否设为主邮箱。
    #[serde(default)]
    pub is_primary: bool,
}

/// 公开站点信息。
pub async fn meta(State(state): State<AppState>) -> Result<Json<MetaView>, AppError> {
    let settings = state.settings.get()?;
    Ok(Json(MetaView {
        registration_enabled: settings.registration_enabled,
        default_visibility: settings.default_visibility,
        ssh_enabled: state.config.ssh_bind.is_some(),
        ssh_url: state.config.ssh_url.clone(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }))
}

/// 列出当前用户绑定的提交邮箱。
pub async fn list_emails(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<UserEmailView>>, AppError> {
    Ok(Json(state.auth.list_emails(&user)?))
}

/// 新增提交邮箱。
pub async fn add_email(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Json(payload): Json<EmailCreate>,
) -> Result<Json<UserEmailView>, AppError> {
    Ok(Json(state.auth.add_email(&user, &payload.email)?))
}

/// 删除提交邮箱。
pub async fn delete_email(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    state.auth.delete_email(&user, &id)?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

/// 设为主邮箱。
pub async fn set_primary_email(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<EmailUpdate>,
) -> Result<Json<UserView>, AppError> {
    if !payload.is_primary {
        return Err(AppError::BadRequest("仅支持设为主邮箱".to_string()));
    }

    Ok(Json(state.auth.set_primary_email(&user, &id)?))
}

/// 更新当前用户的界面主题。
pub async fn update_theme(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Json(payload): Json<ThemeUpdate>,
) -> Result<Json<UserView>, AppError> {
    let updated = state.auth.update_theme(&user, payload.theme)?;
    Ok(Json(updated))
}

/// 列出当前用户的 SSH 公钥。
pub async fn list_ssh_keys(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<SshKeyView>>, AppError> {
    Ok(Json(state.auth.list_ssh_keys(&user)?))
}

/// 新增 SSH 公钥。
pub async fn add_ssh_key(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Json(payload): Json<SshKeyCreate>,
) -> Result<Json<SshKeyView>, AppError> {
    let key = state
        .auth
        .add_ssh_key(&user, &payload.name, &payload.public_key)?;
    Ok(Json(key))
}

/// 删除 SSH 公钥。
pub async fn delete_ssh_key(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Path(key_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    state.auth.delete_ssh_key(&user, &key_id)?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

/// 更新当前用户头像。
pub async fn update_avatar(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Json(payload): Json<AvatarUpdate>,
) -> Result<Json<UserView>, AppError> {
    let auth = state.auth.clone();
    let updated = tokio::task::spawn_blocking(move || auth.update_avatar(&user, payload))
        .await
        .map_err(|error| AppError::Internal(format!("头像更新任务失败: {error}")))??;

    Ok(Json(updated))
}

/// 读取用户上传头像。
pub async fn avatar(
    State(state): State<AppState>,
    Path(username): Path<String>,
) -> Result<Response, AppError> {
    let image = state
        .auth
        .avatar_image(&username)?
        .ok_or_else(|| AppError::NotFound("头像不存在".to_string()))?;
    let bytes = STANDARD
        .decode(&image.data)
        .map_err(|_| AppError::Internal("头像数据损坏".to_string()))?;

    let mut response = (StatusCode::OK, bytes).into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(&image.mime)
            .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream")),
    );
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=31536000, immutable"),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    Ok(response)
}
