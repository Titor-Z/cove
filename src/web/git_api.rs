//! Git Smart HTTP 接口。
//!
//! 传输层复用 `gitserver-core` / `gitserver-http`，本模块只负责：
//! - 从 URL 解析仓库相对路径；
//! - 解析 Basic / Bearer 凭证并按仓库权限放行；
//! - 推送成功后更新仓库时间戳。

use axum::{
    body::Bytes,
    extract::{Path, Query, State},
    http::{HeaderMap, header},
    response::{IntoResponse, Response},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use gitserver_http::handlers::{self, ServiceKind};
use serde::Deserialize;

use crate::{
    error::AppError,
    models::{Repository, User},
    state::AppState,
};

/// `info/refs` 查询参数。
#[derive(Debug, Deserialize)]
pub struct InfoRefsQuery {
    /// Git 服务名。
    pub service: String,
}

/// 处理 `GET /{owner}/{repo}/info/refs`。
pub async fn info_refs(
    State(state): State<AppState>,
    Path((owner, repo_name)): Path<(String, String)>,
    Query(query): Query<InfoRefsQuery>,
    headers: HeaderMap,
) -> Response {
    let service = match query.service.as_str() {
        "git-upload-pack" => ServiceKind::UploadPack,
        "git-receive-pack" => ServiceKind::ReceivePack,
        other => {
            return AppError::BadRequest(format!("不支持的 Git 服务: {other}")).into_response();
        }
    };

    let (repository, _user) = match resolve_repository(
        &state,
        &headers,
        &owner,
        &repo_name,
        service == ServiceKind::ReceivePack,
    ) {
        Ok(resolved) => resolved,
        Err(error) => return error.into_response(),
    };

    let relative = relative_path(&repository);
    match handlers::info_refs_endpoint(&state.git_state, &relative, service, headers).await {
        Ok(response) => response.into_response(),
        Err(error) => error.into_response(),
    }
}

/// 处理 `POST /{owner}/{repo}/git-upload-pack`。
pub async fn upload_pack(
    State(state): State<AppState>,
    Path((owner, repo_name)): Path<(String, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let (repository, _user) = match resolve_repository(&state, &headers, &owner, &repo_name, false) {
        Ok(resolved) => resolved,
        Err(error) => return error.into_response(),
    };

    let relative = relative_path(&repository);
    match handlers::rpc_endpoint(
        &state.git_state,
        &relative,
        ServiceKind::UploadPack,
        headers,
        body,
    )
    .await
    {
        Ok(response) => response.into_response(),
        Err(error) => error.into_response(),
    }
}

/// 处理 `POST /{owner}/{repo}/git-receive-pack`。
pub async fn receive_pack(
    State(state): State<AppState>,
    Path((owner, repo_name)): Path<(String, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let (repository, pusher) = match resolve_repository(&state, &headers, &owner, &repo_name, true) {
        Ok(resolved) => resolved,
        Err(error) => return error.into_response(),
    };

    let relative = relative_path(&repository);
    // 推送前记录引用快照，成功后据此找出本次新增提交的作者邮箱。
    let path = state.repos.repo_path(&repository);
    let before = crate::git::GitBrowser::references_snapshot(&path).ok();
    let result = handlers::rpc_endpoint(
        &state.git_state,
        &relative,
        ServiceKind::ReceivePack,
        headers,
        body,
    )
    .await;

    match result {
        Ok(response) => {
            if response.status().is_success() {
                bind_pushed_emails(&state, pusher.as_ref(), &path, before.as_ref());
                if let Err(error) = state.repos.mark_pushed(&repository) {
                    tracing::warn!(error = %error, "推送后更新时间戳失败");
                }
            }
            response.into_response()
        }
        Err(error) => error.into_response(),
    }
}

/// 解析并鉴权仓库，写入时必须返回推送者。
fn resolve_repository(
    state: &AppState,
    headers: &HeaderMap,
    owner: &str,
    repo_name: &str,
    write: bool,
) -> Result<(Repository, Option<User>), AppError> {
    let name = repo_name.strip_suffix(".git").unwrap_or(repo_name);
    let repository = state.repos.find(owner, name)?;
    let user = authenticate_git_user(state, headers)?;

    if write {
        let user = user.ok_or(AppError::Unauthorized)?;
        return match state.repos.can_write(&repository, &user) {
            true => Ok((repository, Some(user))),
            false => Err(AppError::Forbidden),
        };
    }

    match state.repos.can_read(&repository, user.as_ref()) {
        true => Ok((repository, user)),
        false => Err(AppError::Unauthorized),
    }
}

/// 将本次推送新增提交的作者邮箱绑定到推送者。
///
/// 属于尽力而为的后台补充，任何失败只记录日志，不影响推送结果。
fn bind_pushed_emails(
    state: &AppState,
    pusher: Option<&User>,
    path: &std::path::Path,
    before: Option<&std::collections::HashMap<String, gix::ObjectId>>,
) {
    let Some((user, before)) = pusher.zip(before) else {
        return;
    };

    let emails = match crate::git::GitBrowser::added_author_emails(path, before, 20) {
        Ok(emails) => emails,
        Err(error) => {
            tracing::warn!(%error, "推送新增提交解析失败");
            return;
        }
    };

    match state.auth.bind_push_emails(user, &emails, 5) {
        Ok(bound) if bound > 0 => {
            tracing::info!(user = %user.username, bound, "推送邮箱已自动绑定");
        }
        Ok(_) => {}
        Err(error) => tracing::warn!(%error, user = %user.username, "推送邮箱自动绑定失败"),
    }
}

/// 从 Authorization 头解析 Git 用户。
fn authenticate_git_user(state: &AppState, headers: &HeaderMap) -> Result<Option<User>, AppError> {
    let Some(value) = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
    else {
        return Ok(None);
    };

    if let Some(token) = value.strip_prefix("Bearer ") {
        return state.auth.authenticate_token(token.trim());
    }

    let Some(encoded) = value.strip_prefix("Basic ") else {
        return Ok(None);
    };

    let decoded = STANDARD
        .decode(encoded.trim())
        .map_err(|_| AppError::Unauthorized)?;
    let text = String::from_utf8(decoded).map_err(|_| AppError::Unauthorized)?;
    let (username, secret) = text.split_once(':').ok_or(AppError::Unauthorized)?;
    state.auth.authenticate_secret(username, secret)
}

/// 返回 gitserver 使用的相对路径。
fn relative_path(repository: &Repository) -> String {
    format!("{}/{}.git", repository.owner, repository.name)
}
