//! 数据访问层。
//!
//! 每个 Store 封装一个集合的查询与写入，向上层服务隐藏 nodblite 的
//! `Filter` / `Update` 细节，保持服务层语义清晰。

pub mod audit_store;
pub mod avatar_store;
pub mod release_store;
pub mod repo_logo_store;
pub mod repository_store;
pub mod session_store;
pub mod settings_store;
pub mod ssh_key_store;
pub mod token_store;
pub mod user_email_store;
pub mod user_store;

pub use audit_store::AuditStore;
pub use avatar_store::AvatarStore;
pub use release_store::ReleaseStore;
pub use repo_logo_store::RepoLogoStore;
pub use repository_store::RepositoryStore;
pub use session_store::SessionStore;
pub use settings_store::SettingsStore;
pub use ssh_key_store::SshKeyStore;
pub use token_store::TokenStore;
pub use user_email_store::UserEmailStore;
pub use user_store::UserStore;

use nodblite::query::Filter;
use serde_json::Value;

use crate::error::AppError;

/// 将 JSON 值解析为 nodblite 过滤器。
pub fn parse_filter(value: Value) -> Result<Filter, AppError> {
    Filter::from_value(&value)
        .map_err(|error| AppError::Internal(format!("过滤器解析失败: {error}")))
}
