//! 应用共享状态。
//!
//! 通过 `Arc` 在请求之间共享配置、服务与数据库句柄。

use std::sync::Arc;

use gitserver_http::SharedState;

use crate::{
    config::Config,
    service::{AdminService, AuthService, RepoService},
    store::{ReleaseStore, SettingsStore},
};

/// 应用共享状态。
#[derive(Clone)]
pub struct AppState {
    /// 运行配置。
    pub config: Arc<Config>,
    /// 认证服务。
    pub auth: Arc<AuthService>,
    /// 仓库服务。
    pub repos: Arc<RepoService>,
    /// 管理员服务。
    pub admin: Arc<AdminService>,
    /// 用户数据访问，用于提交作者映射。
    pub users: Arc<crate::store::UserStore>,
    /// 提交邮箱数据访问，用于提交作者映射。
    pub emails: Arc<crate::store::UserEmailStore>,
    /// 站点设置数据访问。
    pub settings: Arc<SettingsStore>,
    /// 发行数据访问。
    pub releases: Arc<ReleaseStore>,
    /// gitserver 共享状态，用于 Smart HTTP 传输。
    pub git_state: SharedState,
}
