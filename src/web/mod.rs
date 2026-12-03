//! HTTP 路由与接口层。

pub mod admin_api;
pub mod auth_api;
pub mod browse_api;
pub mod extractors;
pub mod git_api;
pub mod profile_api;
pub mod repo_api;
pub mod static_assets;

use axum::{
    Json, Router,
    routing::{delete, get, post},
};

use crate::{state::AppState, web::static_assets::serve};

/// 构建完整路由。
pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/meta", get(profile_api::meta))
        .route(
            "/api/profile/avatar",
            axum::routing::patch(profile_api::update_avatar),
        )
        .route(
            "/api/profile/theme",
            axum::routing::patch(profile_api::update_theme),
        )
        .route(
            "/api/profile/ssh-keys",
            get(profile_api::list_ssh_keys).post(profile_api::add_ssh_key),
        )
        .route(
            "/api/profile/ssh-keys/{id}",
            delete(profile_api::delete_ssh_key),
        )
        .route("/api/users/{username}/avatar", get(profile_api::avatar))
        .route("/api/auth/register", post(auth_api::register))
        .route("/api/auth/login", post(auth_api::login))
        .route("/api/auth/logout", post(auth_api::logout))
        .route("/api/auth/me", get(auth_api::me))
        .route(
            "/api/tokens",
            get(auth_api::list_tokens).post(auth_api::create_token),
        )
        .route("/api/tokens/{id}", delete(auth_api::delete_token))
        .route(
            "/api/repos",
            get(repo_api::list_repos).post(repo_api::create_repo),
        )
        .route(
            "/api/repos/{owner}/{repo}",
            get(repo_api::get_repo)
                .patch(repo_api::update_repo)
                .delete(repo_api::delete_repo),
        )
        .route(
            "/api/repos/{owner}/{repo}/branches",
            get(browse_api::list_branches),
        )
        .route(
            "/api/repos/{owner}/{repo}/commits",
            get(browse_api::list_commits),
        )
        .route(
            "/api/repos/{owner}/{repo}/tree",
            get(browse_api::list_tree_root),
        )
        .route(
            "/api/repos/{owner}/{repo}/tree/{*path}",
            get(browse_api::list_tree),
        )
        .route(
            "/api/repos/{owner}/{repo}/blob/{*path}",
            get(browse_api::get_blob),
        )
        .route(
            "/api/repos/{owner}/{repo}/readme",
            get(browse_api::get_readme),
        )
        .route("/api/admin/overview", get(admin_api::overview))
        .route(
            "/api/admin/settings",
            get(admin_api::settings).patch(admin_api::update_settings),
        )
        .route("/api/admin/users", get(admin_api::list_users))
        .route(
            "/api/admin/users/{id}",
            axum::routing::patch(admin_api::update_user),
        )
        .route("/api/admin/repos", get(admin_api::list_repos))
        .route(
            "/api/admin/repos/{owner}/{repo}",
            delete(admin_api::delete_repo),
        )
        .route("/api/admin/audit", get(admin_api::list_audit))
        // Git Smart HTTP。放在 API 之后，避免与静态资源路由冲突。
        .route("/{owner}/{repo}/info/refs", get(git_api::info_refs))
        .route(
            "/{owner}/{repo}/git-upload-pack",
            post(git_api::upload_pack),
        )
        .route(
            "/{owner}/{repo}/git-receive-pack",
            post(git_api::receive_pack),
        )
        .fallback(serve)
        .with_state(state)
}

/// 健康检查。
async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}
