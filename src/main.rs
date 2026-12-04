//! forge 服务端启动入口。
//!
//! 负责加载配置、打开数据库、初始化各领域服务，并启动 HTTP 服务。

mod config;
mod error;
mod git;
mod models;
mod security;
mod service;
mod ssh;
mod state;
mod store;
mod util;
mod web;

use std::sync::Arc;

use gitserver_http::{AuthConfig, ServicePolicy, SharedState};
use nodblite::Database;
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

use crate::{
    config::Config,
    models::UserEmail,
    service::{AdminService, AuthService, RepoService},
    state::AppState,
    store::{
        AuditStore, AvatarStore, ReleaseStore, RepoLogoStore, RepositoryStore, SessionStore,
        SettingsStore, SshKeyStore, TokenStore, UserEmailStore, UserStore,
    },
    util::normalize_email,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();

    let config = Arc::new(Config::from_env()?);
    config.ensure_directories()?;

    let database = Arc::new(open_database(&config)?);
    ensure_indexes(&database)?;

    let users = Arc::new(UserStore::new(database.clone()));
    let repositories = Arc::new(RepositoryStore::new(database.clone()));
    let sessions = Arc::new(SessionStore::new(database.clone()));
    let tokens = Arc::new(TokenStore::new(database.clone()));
    let audits = Arc::new(AuditStore::new(database.clone()));
    let settings = Arc::new(SettingsStore::new(database.clone()));
    let avatars = Arc::new(AvatarStore::new(database.clone()));
    let ssh_keys = Arc::new(SshKeyStore::new(database.clone()));
    let releases = Arc::new(ReleaseStore::new(database.clone()));
    let repo_logos = Arc::new(RepoLogoStore::new(database.clone()));
    let emails = Arc::new(UserEmailStore::new(database.clone()));

    // 回填历史用户的注册邮箱，使旧数据也能关联提交作者。
    migrate_user_emails(&users, &emails)?;

    let git_state = SharedState::with_dynamic_registry(
        AuthConfig::default(),
        ServicePolicy {
            upload_pack: true,
            upload_pack_v2: true,
            receive_pack: true,
        },
    );

    let repo_service = Arc::new(RepoService::new(
        repositories.clone(),
        releases.clone(),
        repo_logos,
        config.git_root.clone(),
        git_state.clone(),
    ));
    repo_service.sync_registry()?;

    let admin_service = Arc::new(AdminService::new(
        users.clone(),
        repositories,
        tokens.clone(),
        sessions.clone(),
        settings.clone(),
        audits,
        repo_service.clone(),
    ));

    let auth_service = Arc::new(AuthService::new(
        users.clone(),
        sessions,
        tokens.clone(),
        settings.clone(),
        avatars,
        ssh_keys,
        emails.clone(),
        config.clone(),
    ));

    let state = AppState {
        config: config.clone(),
        auth: auth_service,
        repos: repo_service,
        admin: admin_service,
        users,
        emails,
        settings,
        releases,
        git_state,
    };

    if let Some(bind) = config.ssh_bind {
        let host_key = ssh::load_or_create_host_key(&config)?;
        let ssh_state = state.clone();
        tokio::spawn(async move {
            if let Err(error) = ssh::serve(ssh_state, bind, host_key).await {
                tracing::error!(%error, "SSH 服务退出");
            }
        });
        tracing::info!(address = %bind, "forge SSH 已启动");
    }

    let router = web::build_router(state).layer(TraceLayer::new_for_http());
    let listener = TcpListener::bind(config.bind_address).await?;

    tracing::info!(
        address = %config.bind_address,
        data = %config.data_dir.display(),
        "forge 已启动"
    );

    axum::serve(listener, router).await?;
    Ok(())
}

/// 初始化日志订阅器。
fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("forge=info,tower_http=info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

/// 打开或创建 nodblite 数据库。
fn open_database(config: &Config) -> Result<Database, Box<dyn std::error::Error>> {
    if config.database_path.exists() {
        Ok(Database::open(&config.database_path)?)
    } else {
        Ok(Database::create(&config.database_path)?)
    }
}

/// 创建唯一索引，保证用户名、仓库名与 Token 摘要不重复。
fn ensure_indexes(database: &Database) -> Result<(), Box<dyn std::error::Error>> {
    database.create_index("users", "uniq_username", "username", true, false)?;
    database.create_index_composite(
        "repositories",
        "uniq_owner_name",
        &["owner", "name"],
        true,
        false,
    )?;
    database.create_index_composite(
        "releases",
        "uniq_release_repo_tag",
        &["repo_id", "tag_name"],
        true,
        false,
    )?;
    database.create_index("tokens", "uniq_token_hash", "token_hash", true, false)?;
    database.create_index(
        "ssh_keys",
        "uniq_ssh_fingerprint",
        "fingerprint",
        true,
        false,
    )?;
    // 一个邮箱只能属于一个账号。
    database.create_index("user_emails", "uniq_email", "email", true, false)?;
    Ok(())
}

/// 把历史用户的注册邮箱回填为邮箱绑定记录。
///
/// 已有绑定或邮箱被其他账号占用时跳过，因此可重复执行。
fn migrate_user_emails(
    users: &UserStore,
    emails: &UserEmailStore,
) -> Result<(), Box<dyn std::error::Error>> {
    for user in users.list_all()? {
        let Some(raw) = user.email.as_deref() else {
            continue;
        };
        let email = normalize_email(raw);
        if email.is_empty() || emails.find_by_email(&email)?.is_some() {
            continue;
        }

        let binding = UserEmail {
            id: nodblite::document::ObjectId::generate(),
            user_id: user.id.clone(),
            email,
            is_primary: true,
            created_at: user.created_at.clone(),
        };
        if let Err(error) = emails.insert(&binding) {
            tracing::warn!(%error, user = %user.username, "历史邮箱回填失败");
        }
    }

    Ok(())
}
