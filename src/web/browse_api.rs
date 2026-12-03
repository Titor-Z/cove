//! 代码浏览 API。

use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde::Deserialize;

use crate::{
    error::AppError,
    git::{BlobInfo, BranchInfo, CommitInfo, GitBrowser, TreeResponse},
    state::AppState,
    web::extractors::MaybeUser,
};

/// 提交列表查询参数。
#[derive(Debug, Deserialize)]
pub struct CommitQuery {
    /// 分支名或提交 ID。
    #[serde(rename = "ref")]
    pub revision: Option<String>,
    /// 跳过条数。
    #[serde(default)]
    pub skip: usize,
    /// 返回条数。
    #[serde(default = "default_limit")]
    pub limit: usize,
}

/// 路径查询参数。
#[derive(Debug, Deserialize)]
pub struct RevisionQuery {
    /// 分支名或提交 ID。
    #[serde(rename = "ref")]
    pub revision: Option<String>,
}

/// 默认提交返回条数。
fn default_limit() -> usize {
    30
}

/// 列出分支。
pub async fn list_branches(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
) -> Result<Json<Vec<BranchInfo>>, AppError> {
    let repository = state.repos.find_readable(&owner, &name, user.as_ref())?;
    let path = state.repos.repo_path(&repository);

    let branches = tokio::task::spawn_blocking(move || GitBrowser::branches(&path))
        .await
        .map_err(|error| AppError::Internal(format!("分支读取任务失败: {error}")))??;

    Ok(Json(branches))
}

/// 列出提交历史。
pub async fn list_commits(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
    Query(query): Query<CommitQuery>,
) -> Result<Json<Vec<CommitInfo>>, AppError> {
    let repository = state.repos.find_readable(&owner, &name, user.as_ref())?;
    let path = state.repos.repo_path(&repository);
    let limit = query.limit.clamp(1, 200);

    let commits = tokio::task::spawn_blocking(move || {
        GitBrowser::commits(&path, query.revision.as_deref(), query.skip, limit)
    })
    .await
    .map_err(|error| AppError::Internal(format!("提交读取任务失败: {error}")))??;

    Ok(Json(commits))
}

/// 列出根目录内容。
pub async fn list_tree_root(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
    Query(query): Query<RevisionQuery>,
) -> Result<Json<TreeResponse>, AppError> {
    load_tree(state, user, owner, name, String::new(), query).await
}

/// 列出子目录内容。
pub async fn list_tree(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
    Path((owner, name, path)): Path<(String, String, String)>,
    Query(query): Query<RevisionQuery>,
) -> Result<Json<TreeResponse>, AppError> {
    load_tree(state, user, owner, name, path, query).await
}

/// 目录读取的公共实现。
async fn load_tree(
    state: AppState,
    user: Option<crate::models::User>,
    owner: String,
    name: String,
    directory: String,
    query: RevisionQuery,
) -> Result<Json<TreeResponse>, AppError> {
    let repository = state.repos.find_readable(&owner, &name, user.as_ref())?;
    let repo_path = state.repos.repo_path(&repository);

    let tree = tokio::task::spawn_blocking(move || {
        GitBrowser::tree(&repo_path, query.revision.as_deref(), &directory)
    })
    .await
    .map_err(|error| AppError::Internal(format!("目录读取任务失败: {error}")))??;

    Ok(Json(tree))
}

/// 读取文件内容。
pub async fn get_blob(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
    Path((owner, name, path)): Path<(String, String, String)>,
    Query(query): Query<RevisionQuery>,
) -> Result<Json<BlobInfo>, AppError> {
    let repository = state.repos.find_readable(&owner, &name, user.as_ref())?;
    let repo_path = state.repos.repo_path(&repository);

    let blob = tokio::task::spawn_blocking(move || {
        GitBrowser::blob(&repo_path, query.revision.as_deref(), &path)
    })
    .await
    .map_err(|error| AppError::Internal(format!("文件读取任务失败: {error}")))??;

    Ok(Json(blob))
}

/// 读取 README。
pub async fn get_readme(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
    Query(query): Query<RevisionQuery>,
) -> Result<Json<Option<BlobInfo>>, AppError> {
    let repository = state.repos.find_readable(&owner, &name, user.as_ref())?;
    let repo_path = state.repos.repo_path(&repository);

    let readme = tokio::task::spawn_blocking(move || {
        GitBrowser::readme(&repo_path, query.revision.as_deref())
    })
    .await
    .map_err(|error| AppError::Internal(format!("README 读取任务失败: {error}")))??;

    Ok(Json(readme))
}
