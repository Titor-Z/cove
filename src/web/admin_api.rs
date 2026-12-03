//! 管理员控制台 API。
//!
//! 所有接口都通过 [`AdminUser`] 提取器校验管理员身份，非管理员返回 403。

use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde::Deserialize;

use crate::{
    error::AppError,
    models::{
        AdminOverview, AdminUserView, AuditLogView, RepositoryView, SettingsView, UserView,
        Visibility,
    },
    service::{AdminSettingsUpdate, AdminUserUpdate},
    state::AppState,
    web::extractors::AdminUser,
};

/// 修改用户状态的请求体。
#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    /// 是否设为管理员，省略表示不修改。
    #[serde(default)]
    pub is_admin: Option<bool>,
    /// 是否禁用账号，省略表示不修改。
    #[serde(default)]
    pub is_disabled: Option<bool>,
}

/// 修改站点设置的请求体。
#[derive(Debug, Deserialize)]
pub struct UpdateSettingsRequest {
    /// 是否允许注册，省略表示不修改。
    #[serde(default)]
    pub registration_enabled: Option<bool>,
    /// 默认仓库可见性，省略表示不修改。
    #[serde(default)]
    pub default_visibility: Option<Visibility>,
}

/// 审计日志查询参数。
#[derive(Debug, Deserialize)]
pub struct AuditQuery {
    /// 返回条数，默认 50。
    #[serde(default = "default_audit_limit")]
    pub limit: usize,
}

/// 审计日志默认返回条数。
fn default_audit_limit() -> usize {
    50
}

/// 实例概览统计。
pub async fn overview(
    AdminUser(_admin): AdminUser,
    State(state): State<AppState>,
) -> Result<Json<AdminOverview>, AppError> {
    Ok(Json(state.admin.overview()?))
}

/// 读取站点设置。
pub async fn settings(
    AdminUser(_admin): AdminUser,
    State(state): State<AppState>,
) -> Result<Json<SettingsView>, AppError> {
    Ok(Json(state.admin.settings()?))
}

/// 修改站点设置。
pub async fn update_settings(
    AdminUser(actor): AdminUser,
    State(state): State<AppState>,
    Json(payload): Json<UpdateSettingsRequest>,
) -> Result<Json<SettingsView>, AppError> {
    let admin = state.admin.clone();
    let input = AdminSettingsUpdate {
        registration_enabled: payload.registration_enabled,
        default_visibility: payload.default_visibility,
    };

    let updated = tokio::task::spawn_blocking(move || admin.update_settings(&actor, input))
        .await
        .map_err(|error| AppError::Internal(format!("设置更新任务失败: {error}")))??;

    Ok(Json(updated))
}

/// 列出全部用户。
pub async fn list_users(
    AdminUser(_admin): AdminUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<AdminUserView>>, AppError> {
    Ok(Json(state.admin.list_users()?))
}

/// 修改用户的管理员或禁用状态。
pub async fn update_user(
    AdminUser(actor): AdminUser,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<Json<UserView>, AppError> {
    let admin = state.admin.clone();
    let input = AdminUserUpdate {
        is_admin: payload.is_admin,
        is_disabled: payload.is_disabled,
    };

    let updated = tokio::task::spawn_blocking(move || admin.update_user(&actor, &user_id, input))
        .await
        .map_err(|error| AppError::Internal(format!("用户更新任务失败: {error}")))??;

    Ok(Json(updated))
}

/// 列出全部仓库。
pub async fn list_repos(
    AdminUser(_admin): AdminUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<RepositoryView>>, AppError> {
    Ok(Json(state.admin.list_repos(&state.config.base_url)?))
}

/// 删除任意用户的仓库。
pub async fn delete_repo(
    AdminUser(actor): AdminUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
) -> Result<Json<serde_json::Value>, AppError> {
    let admin = state.admin.clone();
    tokio::task::spawn_blocking(move || admin.delete_repo(&actor, &owner, &name))
        .await
        .map_err(|error| AppError::Internal(format!("仓库删除任务失败: {error}")))??;

    Ok(Json(serde_json::json!({ "ok": true })))
}

/// 查询最近的审计日志。
pub async fn list_audit(
    AdminUser(_admin): AdminUser,
    State(state): State<AppState>,
    Query(query): Query<AuditQuery>,
) -> Result<Json<Vec<AuditLogView>>, AppError> {
    Ok(Json(state.admin.list_audit(query.limit)?))
}
