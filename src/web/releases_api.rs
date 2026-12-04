//! 发行相关 API。
//!
//! 发行挂在 Git 标签上：读取需要仓库可见权限，写入需要仓库管理权限。
//! 草稿仅在管理视角可见，公开列表与详情会过滤掉草稿。

use axum::{
    Json,
    extract::{Path, State},
};
use nodblite::query::Update;
use serde::Deserialize;
use serde_json::json;

use crate::{
    error::AppError,
    git::GitBrowser,
    models::{Release, ReleaseView},
    state::AppState,
    util::now_rfc3339,
    web::extractors::{CurrentUser, MaybeUser},
};

/// 发行说明最大字节数。
const MAX_BODY_BYTES: usize = 64 * 1024;

/// 发行标题最大字符数。
const MAX_NAME_CHARS: usize = 120;

/// 创建发行请求体。
#[derive(Debug, Deserialize)]
pub struct CreateReleaseRequest {
    /// 关联标签名。
    pub tag_name: String,
    /// 标题，省略时使用标签名。
    #[serde(default)]
    pub name: String,
    /// 发行说明。
    #[serde(default)]
    pub body: String,
    /// 是否为预发布。
    #[serde(default)]
    pub is_prerelease: bool,
    /// 是否为草稿。
    #[serde(default)]
    pub is_draft: bool,
}

/// 更新发行请求体，字段为 `None` 表示保持不变。
#[derive(Debug, Deserialize)]
pub struct UpdateReleaseRequest {
    /// 新标题。
    pub name: Option<String>,
    /// 新说明。
    pub body: Option<String>,
    /// 新预发布标记。
    pub is_prerelease: Option<bool>,
    /// 新草稿标记。
    pub is_draft: Option<bool>,
}

/// 删除发行响应体。
#[derive(Debug, serde::Serialize)]
pub struct DeleteReleaseResponse {
    /// 是否删除成功。
    pub ok: bool,
}

/// 列出仓库发行。
pub async fn list_releases(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
) -> Result<Json<Vec<ReleaseView>>, AppError> {
    let repository = state.repos.find_readable(&owner, &name, user.as_ref())?;
    let can_manage = user
        .as_ref()
        .is_some_and(|current| current.is_admin || current.username == repository.owner);
    let releases = state
        .releases
        .list_for_repo(&repository.id)?
        .into_iter()
        .filter(|release| can_manage || !release.is_draft)
        .map(|release| release.view(&repository.owner, &repository.name))
        .collect();

    Ok(Json(releases))
}

/// 读取单个发行。
pub async fn get_release(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
    Path((owner, name, tag)): Path<(String, String, String)>,
) -> Result<Json<ReleaseView>, AppError> {
    let repository = state.repos.find_readable(&owner, &name, user.as_ref())?;
    let release = state
        .releases
        .find_by_tag(&repository.id, &tag)?
        .ok_or_else(|| AppError::NotFound(format!("发行 {tag}")))?;
    let can_manage = user
        .as_ref()
        .is_some_and(|current| current.is_admin || current.username == repository.owner);

    if release.is_draft && !can_manage {
        return Err(AppError::NotFound(format!("发行 {tag}")));
    }

    Ok(Json(release.view(&repository.owner, &repository.name)))
}

/// 创建发行。
pub async fn create_release(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
    Json(payload): Json<CreateReleaseRequest>,
) -> Result<Json<ReleaseView>, AppError> {
    let repository = state.repos.find_writable(&owner, &name, &user)?;
    let tag_name = payload.tag_name.trim().to_string();
    if tag_name.is_empty() {
        return Err(AppError::BadRequest("标签名不能为空".into()));
    }
    if state.releases.find_by_tag(&repository.id, &tag_name)?.is_some() {
        return Err(AppError::Conflict(format!("标签 {tag_name} 已有发行")));
    }

    let path = state.repos.repo_path(&repository);
    let existed = tag_name.clone();
    let tags = tokio::task::spawn_blocking(move || GitBrowser::tags(&path))
        .await
        .map_err(|error| AppError::Internal(format!("标签读取任务失败: {error}")))??;
    if !tags.iter().any(|tag| tag.name == existed) {
        return Err(AppError::BadRequest(format!("标签 {existed} 不存在")));
    }

    let name = normalize_name(&payload.name, &tag_name)?;
    let body = normalize_body(&payload.body)?;
    let now = now_rfc3339();
    let release = Release {
        id: nodblite::document::ObjectId::generate(),
        repo_id: repository.id.clone(),
        tag_name: tag_name.clone(),
        name,
        body,
        is_prerelease: payload.is_prerelease,
        is_draft: payload.is_draft,
        author: user.username.clone(),
        created_at: now.clone(),
        updated_at: now,
    };
    state.releases.insert(&release)?;

    Ok(Json(release.view(&repository.owner, &repository.name)))
}

/// 更新发行。
pub async fn update_release(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Path((owner, name, tag)): Path<(String, String, String)>,
    Json(payload): Json<UpdateReleaseRequest>,
) -> Result<Json<ReleaseView>, AppError> {
    let repository = state.repos.find_writable(&owner, &name, &user)?;
    let release = state
        .releases
        .find_by_tag(&repository.id, &tag)?
        .ok_or_else(|| AppError::NotFound(format!("发行 {tag}")))?;

    let name = match payload.name {
        Some(value) => normalize_name(&value, &release.tag_name)?,
        None => release.name.clone(),
    };
    let body = match payload.body {
        Some(value) => normalize_body(&value)?,
        None => release.body.clone(),
    };
    let update = Update::from_value(&json!({
        "$set": {
            "name": name,
            "body": body,
            "is_prerelease": payload.is_prerelease.unwrap_or(release.is_prerelease),
            "is_draft": payload.is_draft.unwrap_or(release.is_draft),
            "updated_at": now_rfc3339(),
        }
    }))
    .map_err(|error| AppError::Internal(format!("发行更新解析失败: {error}")))?;
    state.releases.update(&release.id, &update)?;

    let updated = state
        .releases
        .find_by_tag(&repository.id, &tag)?
        .ok_or_else(|| AppError::NotFound(format!("发行 {tag}")))?;
    Ok(Json(updated.view(&repository.owner, &repository.name)))
}

/// 删除发行。
pub async fn delete_release(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Path((owner, name, tag)): Path<(String, String, String)>,
) -> Result<Json<DeleteReleaseResponse>, AppError> {
    let repository = state.repos.find_writable(&owner, &name, &user)?;
    let release = state
        .releases
        .find_by_tag(&repository.id, &tag)?
        .ok_or_else(|| AppError::NotFound(format!("发行 {tag}")))?;
    state.releases.delete(&release.id)?;

    Ok(Json(DeleteReleaseResponse { ok: true }))
}

/// 校验并整理标题，空标题回落为标签名。
fn normalize_name(value: &str, fallback: &str) -> Result<String, AppError> {
    let name = value.trim();
    let name = if name.is_empty() { fallback } else { name };
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::BadRequest(format!(
            "标题不能超过 {MAX_NAME_CHARS} 个字符"
        )));
    }
    Ok(name.to_string())
}

/// 校验发行说明体积，保留原始 Markdown。
fn normalize_body(value: &str) -> Result<String, AppError> {
    if value.len() > MAX_BODY_BYTES {
        return Err(AppError::BadRequest(format!(
            "发行说明不能超过 {} KB",
            MAX_BODY_BYTES / 1024
        )));
    }
    Ok(value.trim().to_string())
}
