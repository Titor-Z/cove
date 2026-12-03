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

    let repository = match resolve_repository(
        &state,
        &headers,
        &owner,
        &repo_name,
        service == ServiceKind::ReceivePack,
    ) {
        Ok(repository) => repository,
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
    let repository = match resolve_repository(&state, &headers, &owner, &repo_name, false) {
        Ok(repository) => repository,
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
    let repository = match resolve_repository(&state, &headers, &owner, &repo_name, true) {
        Ok(repository) => repository,
        Err(error) => return error.into_response(),
    };

    let relative = relative_path(&repository);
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
            if response.status().is_success()
                && let Err(error) = state.repos.mark_pushed(&repository)
            {
                tracing::warn!(error = %error, "推送后更新时间戳失败");
            }
            response.into_response()
        }
        Err(error) => error.into_response(),
    }
}

/// 解析并鉴权仓库。
fn resolve_repository(
    state: &AppState,
    headers: &HeaderMap,
    owner: &str,
    repo_name: &str,
    write: bool,
) -> Result<Repository, AppError> {
    let name = repo_name.strip_suffix(".git").unwrap_or(repo_name);
    let repository = state.repos.find(owner, name)?;
    let user = authenticate_git_user(state, headers)?;

    if write {
        let user = user.ok_or(AppError::Unauthorized)?;
        return match state.repos.can_write(&repository, &user) {
            true => Ok(repository),
            false => Err(AppError::Forbidden),
        };
    }

    match state.repos.can_read(&repository, user.as_ref()) {
        true => Ok(repository),
        false => Err(AppError::Unauthorized),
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
