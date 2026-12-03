//! 仓库相关 API。

use axum::{
    Json,
    extract::{Path, State},
};
use serde::{Deserialize, Serialize};

use crate::{
    error::AppError,
    models::{RepositoryView, Visibility},
    service::{CreateRepoInput, UpdateRepoInput},
    state::AppState,
    web::extractors::{CurrentUser, MaybeUser},
};

/// 创建仓库请求体。
#[derive(Debug, Deserialize)]
pub struct CreateRepoRequest {
    /// 仓库名。
    pub name: String,
    /// 仓库描述。
    #[serde(default)]
    pub description: String,
    /// 可见性，省略时使用站点默认值。
    #[serde(default)]
    pub visibility: Option<Visibility>,
}

/// 更新仓库请求体。
#[derive(Debug, Deserialize)]
pub struct UpdateRepoRequest {
    /// 新的描述，省略时保持不变。
    pub description: Option<String>,
    /// 新的可见性，省略时保持不变。
    pub visibility: Option<Visibility>,
}

/// 删除仓库响应体。
#[derive(Debug, Serialize)]
pub struct DeleteRepoResponse {
    /// 是否删除成功。
    pub ok: bool,
}

/// 列出当前用户可见的仓库。
pub async fn list_repos(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<RepositoryView>>, AppError> {
    let repositories = state.repos.list_visible(user.as_ref())?;
    Ok(Json(
        repositories
            .iter()
            .map(|repository| repository.view(&state.config.base_url))
            .collect(),
    ))
}

/// 创建仓库。
pub async fn create_repo(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateRepoRequest>,
) -> Result<Json<RepositoryView>, AppError> {
    let service = state.repos.clone();
    let base_url = state.config.base_url.clone();
    let visibility = match payload.visibility {
        Some(visibility) => visibility,
        None => state.settings.get()?.default_visibility,
    };
    let input = CreateRepoInput {
        name: payload.name,
        description: payload.description,
        visibility,
    };

    let repository = tokio::task::spawn_blocking(move || service.create(&user, input))
        .await
        .map_err(|error| AppError::Internal(format!("创建仓库任务失败: {error}")))??;

    Ok(Json(repository.view(&base_url)))
}

/// 获取仓库详情。
pub async fn get_repo(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
) -> Result<Json<RepositoryView>, AppError> {
    let repository = state.repos.find_readable(&owner, &name, user.as_ref())?;
    Ok(Json(repository.view(&state.config.base_url)))
}

/// 删除仓库。
pub async fn delete_repo(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
) -> Result<Json<DeleteRepoResponse>, AppError> {
    let repository = state.repos.find_writable(&owner, &name, &user)?;
    let service = state.repos.clone();

    tokio::task::spawn_blocking(move || service.delete(&repository))
        .await
        .map_err(|error| AppError::Internal(format!("删除仓库任务失败: {error}")))??;

    Ok(Json(DeleteRepoResponse { ok: true }))
}

/// 更新仓库描述与可见性。
pub async fn update_repo(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
    Json(payload): Json<UpdateRepoRequest>,
) -> Result<Json<RepositoryView>, AppError> {
    let repository = state.repos.find_writable(&owner, &name, &user)?;
    let service = state.repos.clone();
    let base_url = state.config.base_url.clone();
    let input = UpdateRepoInput {
        description: payload
            .description
            .unwrap_or_else(|| repository.description.clone()),
        visibility: payload.visibility.unwrap_or(repository.visibility),
    };

    let updated = tokio::task::spawn_blocking(move || service.update(&repository, input))
        .await
        .map_err(|error| AppError::Internal(format!("更新仓库任务失败: {error}")))??;

    Ok(Json(updated.view(&base_url)))
}
