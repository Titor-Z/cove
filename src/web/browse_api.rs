//! 代码浏览 API。

use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::{
    error::AppError,
    git::{
        BlobInfo, BranchInfo, CommitInfo, DiffResponse, FileMatch, GitBrowser, LanguageInfo,
        TagInfo, TreeResponse,
    },
    models::AvatarView,
    state::AppState,
    util::normalize_email,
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

/// 差异查询参数，提交改动与两提交对比共用。
#[derive(Debug, Deserialize)]
pub struct DiffQuery {
    /// 单个提交。
    #[serde(rename = "ref")]
    pub revision: Option<String>,
    /// 基准提交。
    #[serde(rename = "from")]
    pub base: Option<String>,
    /// 目标提交。
    #[serde(rename = "to")]
    pub head: Option<String>,
    /// 上下文行数，默认 3。
    pub context: Option<u32>,
    /// 只保留指定文件的差异。
    pub path: Option<String>,
    /// 是否返回行级差异，默认返回。
    pub hunks: Option<bool>,
    /// 是否以共同祖先为基准，对应三点语法。
    pub merge_base: Option<bool>,
}

/// 按查询条件整理差异响应。
fn shape_diff(mut response: DiffResponse, query: &DiffQuery) -> DiffResponse {
    if let Some(path) = query.path.as_deref().filter(|value| !value.is_empty()) {
        response.files.retain(|file| {
            file.path == path || file.previous_path.as_deref() == Some(path)
        });
        response.additions = response.files.iter().map(|file| file.additions).sum();
        response.deletions = response.files.iter().map(|file| file.deletions).sum();
    }

    if query.hunks == Some(false) {
        for file in &mut response.files {
            file.hunks.clear();
        }
    }

    response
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

/// 提交作者关联到的账号信息。
#[derive(Debug, Clone, Serialize)]
pub struct AuthorUser {
    /// 账号名。
    pub username: String,
    /// 账号头像。
    pub avatar: AvatarView,
}

/// 带账号归属的提交视图。
#[derive(Debug, Serialize)]
pub struct CommitView {
    /// 提交本体，字段与原响应保持一致。
    #[serde(flatten)]
    pub commit: CommitInfo,
    /// 作者邮箱绑定的账号，未绑定时为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<AuthorUser>,
}

/// 带账号归属的贡献者视图。
#[derive(Debug, Serialize)]
pub struct ContributorView {
    /// 显示名。
    pub name: String,
    /// 作者邮箱。
    pub email: String,
    /// 提交数。
    pub commits: usize,
    /// 邮箱绑定的账号，未绑定时为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<AuthorUser>,
}

/// 按邮箱批量解析作者账号。
fn resolve_authors(
    state: &AppState,
    emails: &[String],
) -> Result<HashMap<String, AuthorUser>, AppError> {
    let mut cache: HashMap<String, Option<AuthorUser>> = HashMap::new();
    let mut authors = HashMap::new();

    for binding in state.emails.find_by_emails(emails)? {
        if !cache.contains_key(&binding.user_id) {
            let author = state.users.find_by_id(&binding.user_id)?.map(|user| AuthorUser {
                username: user.username.clone(),
                avatar: user.view().avatar,
            });
            cache.insert(binding.user_id.clone(), author);
        }

        if let Some(Some(author)) = cache.get(&binding.user_id) {
            authors.insert(binding.email.clone(), author.clone());
        }
    }

    Ok(authors)
}

/// 文件搜索查询参数。
#[derive(Debug, Deserialize)]
pub struct FileSearchQuery {
    /// 分支名或提交 ID。
    #[serde(rename = "ref")]
    pub revision: Option<String>,
    /// 路径关键字。
    #[serde(default)]
    pub q: String,
    /// 返回条数上限。
    pub limit: Option<usize>,
}

/// 列出全部标签。
pub async fn list_tags(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
) -> Result<Json<Vec<TagInfo>>, AppError> {
    let repository = state.repos.find_readable(&owner, &name, user.as_ref())?;
    let path = state.repos.repo_path(&repository);

    let tags = tokio::task::spawn_blocking(move || GitBrowser::tags(&path))
        .await
        .map_err(|error| AppError::Internal(format!("标签读取任务失败: {error}")))??;

    Ok(Json(tags))
}

/// 列出贡献者，按绑定账号合并。
pub async fn list_contributors(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
    Query(query): Query<RevisionQuery>,
) -> Result<Json<Vec<ContributorView>>, AppError> {
    let repository = state.repos.find_readable(&owner, &name, user.as_ref())?;
    let path = state.repos.repo_path(&repository);
    let revision = query.revision;

    // 先取更多原始作者，合并同一账号的多个邮箱后再截断。
    let contributors = tokio::task::spawn_blocking(move || {
        GitBrowser::contributors(&path, revision.as_deref(), 100)
    })
    .await
    .map_err(|error| AppError::Internal(format!("贡献者统计任务失败: {error}")))??;

    let emails: Vec<String> = contributors
        .iter()
        .map(|contributor| normalize_email(&contributor.email))
        .collect();
    let authors = resolve_authors(&state, &emails)?;

    let mut merged: HashMap<String, ContributorView> = HashMap::new();
    // 记录每组合并前提交数最多的作者，保留其名字与邮箱作为显示信息。
    let mut names: HashMap<String, (usize, String, String)> = HashMap::new();

    for contributor in contributors {
        let email = normalize_email(&contributor.email);
        let user = authors.get(&email).cloned();
        let key = match &user {
            Some(user) => format!("user:{}", user.username),
            None => format!("email:{email}"),
        };

        let best = names.entry(key.clone()).or_insert_with(|| {
            (
                0,
                contributor.name.clone(),
                contributor.email.clone(),
            )
        });
        if contributor.commits > best.0 {
            *best = (
                contributor.commits,
                contributor.name.clone(),
                contributor.email.clone(),
            );
        }

        merged
            .entry(key)
            .and_modify(|view| view.commits += contributor.commits)
            .or_insert(ContributorView {
                name: contributor.name,
                email: contributor.email,
                commits: contributor.commits,
                user,
            });
    }

    for (key, (_, name, email)) in names {
        if let Some(view) = merged.get_mut(&key) {
            view.name = name;
            view.email = email;
        }
    }

    let mut list: Vec<ContributorView> = merged.into_values().collect();
    list.sort_by(|left, right| {
        right
            .commits
            .cmp(&left.commits)
            .then_with(|| left.name.cmp(&right.name))
    });
    list.truncate(20);

    Ok(Json(list))
}

/// 列出语言占比。
pub async fn list_languages(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
    Query(query): Query<RevisionQuery>,
) -> Result<Json<Vec<LanguageInfo>>, AppError> {
    let repository = state.repos.find_readable(&owner, &name, user.as_ref())?;
    let path = state.repos.repo_path(&repository);
    let revision = query.revision;

    let languages = tokio::task::spawn_blocking(move || {
        GitBrowser::languages(&path, revision.as_deref(), 8)
    })
    .await
    .map_err(|error| AppError::Internal(format!("语言统计任务失败: {error}")))??;

    Ok(Json(languages))
}

/// 按路径关键字搜索文件。
pub async fn search_files(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
    Query(query): Query<FileSearchQuery>,
) -> Result<Json<Vec<FileMatch>>, AppError> {
    let repository = state.repos.find_readable(&owner, &name, user.as_ref())?;
    let path = state.repos.repo_path(&repository);
    let limit = query.limit.unwrap_or(20).clamp(1, 50);
    let revision = query.revision;
    let keyword = query.q;

    let matches = tokio::task::spawn_blocking(move || {
        GitBrowser::search_files(&path, revision.as_deref(), &keyword, limit)
    })
    .await
    .map_err(|error| AppError::Internal(format!("文件搜索任务失败: {error}")))??;

    Ok(Json(matches))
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
) -> Result<Json<Vec<CommitView>>, AppError> {
    let repository = state.repos.find_readable(&owner, &name, user.as_ref())?;
    let path = state.repos.repo_path(&repository);
    let limit = query.limit.clamp(1, 200);

    let commits = tokio::task::spawn_blocking(move || {
        GitBrowser::commits(&path, query.revision.as_deref(), query.skip, limit)
    })
    .await
    .map_err(|error| AppError::Internal(format!("提交读取任务失败: {error}")))??;

    let emails: Vec<String> = commits
        .iter()
        .map(|commit| normalize_email(&commit.author_email))
        .collect();
    let authors = resolve_authors(&state, &emails)?;

    let views = commits
        .into_iter()
        .map(|commit| CommitView {
            user: authors.get(&normalize_email(&commit.author_email)).cloned(),
            commit,
        })
        .collect();

    Ok(Json(views))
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

/// 读取单个提交的改动。
pub async fn get_commit_diff(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
    Query(query): Query<DiffQuery>,
) -> Result<Json<DiffResponse>, AppError> {
    let repository = state.repos.find_readable(&owner, &name, user.as_ref())?;
    let repo_path = state.repos.repo_path(&repository);

    let context = query.context.unwrap_or(3).min(100_000);
    let revision = query.revision.clone();
    let diff = tokio::task::spawn_blocking(move || {
        GitBrowser::commit_diff(&repo_path, revision.as_deref(), context)
    })
    .await
    .map_err(|error| AppError::Internal(format!("改动计算任务失败: {error}")))??;

    Ok(Json(shape_diff(diff, &query)))
}

/// 读取两个提交之间的改动。
pub async fn compare_commits(
    MaybeUser(user): MaybeUser,
    State(state): State<AppState>,
    Path((owner, name)): Path<(String, String)>,
    Query(query): Query<DiffQuery>,
) -> Result<Json<DiffResponse>, AppError> {
    let repository = state.repos.find_readable(&owner, &name, user.as_ref())?;
    let repo_path = state.repos.repo_path(&repository);

    let context = query.context.unwrap_or(3).min(100_000);
    let base = query.base.clone();
    let head = query.head.clone();
    let merge_base = query.merge_base.unwrap_or(false);
    let diff = tokio::task::spawn_blocking(move || {
        GitBrowser::compare(&repo_path, base.as_deref(), head.as_deref(), context, merge_base)
    })
    .await
    .map_err(|error| AppError::Internal(format!("对比计算任务失败: {error}")))??;

    Ok(Json(shape_diff(diff, &query)))
}
