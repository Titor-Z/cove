//! 领域模型。
//!
//! 模型只描述持久化结构；对外响应通过 `view` 方法转换为视图对象，
//! 避免口令哈希、Token 摘要等敏感字段泄漏。

pub mod admin;
pub mod audit;
pub mod avatar;
pub mod release;
pub mod repository;
pub mod session;
pub mod settings;
pub mod ssh_key;
pub mod token;
pub mod user;
pub mod user_email;

pub use admin::{AdminOverview, AdminUserView};
pub use audit::{AuditLog, AuditLogView};
pub use avatar::{Avatar, AvatarImage, AvatarUpdate, AvatarView};
pub use release::{Release, ReleaseView};
pub use repository::{RepoLogo, Repository, RepositoryView, Visibility};
pub use session::Session;
pub use settings::{MetaView, SETTINGS_ID, SettingsView, SystemSettings};
pub use ssh_key::{SshKey, SshKeyView};
pub use token::{ApiToken, TokenView};
pub use user::{Theme, User, UserView};
pub use user_email::{UserEmail, UserEmailView};
