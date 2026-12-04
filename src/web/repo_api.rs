//! 仓库相关 API。

use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use base64::{Engine, engine::general_purpose::STANDARD};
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
    /// 新的仓库名，省略时保持不变。
    pub name: Option<String>,
    /// 新的描述，省略时保持不变。
    pub description: Option<String>,
    /// 新的可见性，省略时保持不变。
    pub visibility: Option<Visibility>,
    /// 新的 LOGO 外链地址，省略时保持不变；空串恢复默认图标。
    pub logo_url: Option<String>,
    /// 新的主页地址，省略时保持不变；空串清空。
    pub website: Option<String>,
    /// 新的主题标签，省略时保持不变。
    pub topics: Option<Vec<String>>,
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

/// 更新仓库描述、可见性、LOGO、主页与主题。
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
        name: payload.name,
        description: payload
            .description
            .unwrap_or_else(|| repository.description.clone()),
        visibility: payload.visibility.unwrap_or(repository.visibility),
        logo_url: payload
            .logo_url
            .unwrap_or_else(|| repository.logo_url.clone().unwrap_or_default()),
        website: payload
            .website
            .unwrap_or_else(|| repository.website.clone().unwrap_or_default()),
        topics: payload.topics.unwrap_or_else(|| repository.topics.clone()),
    };

    let updated = tokio::task::spawn_blocking(move || service.update(&repository, input))
        .await
        .map_err(|error| AppError::Internal(format!("更新仓库任务失败: {error}")))??;

    Ok(Json(updated.view(&base_url)))
}

/// 上传项目 LOGO 请求体。
#[derive(Debug, Deserialize)]
pub struct UploadLogoRequest {
    /// 图片 data URL，仅支持 WebP、PNG、JPEG。
    pub data_url: String,
}

/// 上传项目 LOGO，并把仓库的 `logo_url` 指向本站地址。
pub async fn upload_logo(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
    Json(payload): Json<UploadLogoRequest>,
) -> Result<Json<RepositoryView>, AppError> {
    let repository = state.repos.find_writable(&owner, &name, &user)?;
    let service = state.repos.clone();
    let base_url = state.config.base_url.clone();

    let updated = tokio::task::spawn_blocking(move || service.save_logo(&repository, &payload.data_url))
        .await
        .map_err(|error| AppError::Internal(format!("LOGO 上传任务失败: {error}")))??;

    Ok(Json(updated.view(&base_url)))
}

/// 读取项目上传的 LOGO 图片。
pub async fn repo_logo(
    State(state): State<AppState>,
    Path(repository_id): Path<String>,
) -> Result<Response, AppError> {
    let logo = state
        .repos
        .logo_image(&repository_id)?
        .ok_or_else(|| AppError::NotFound("项目 LOGO 不存在".to_string()))?;
    let bytes = STANDARD
        .decode(&logo.data)
        .map_err(|_| AppError::Internal("LOGO 数据损坏".to_string()))?;

    let mut response = (StatusCode::OK, bytes).into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(&logo.mime)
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
