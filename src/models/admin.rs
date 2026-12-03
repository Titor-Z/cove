//! 管理员控制台视图模型。

use serde::{Deserialize, Serialize};

use super::AvatarView;

/// 管理员概览统计。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminOverview {
    /// 用户总数。
    pub users: usize,
    /// 管理员数量。
    pub admins: usize,
    /// 已禁用用户数量。
    pub disabled_users: usize,
    /// 仓库总数。
    pub repositories: usize,
    /// 公开仓库数量。
    pub public_repositories: usize,
    /// 私有仓库数量。
    pub private_repositories: usize,
    /// Token 总数。
    pub tokens: usize,
}

/// 管理员用户列表行。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminUserView {
    /// 用户主键。
    pub id: String,
    /// 登录名。
    pub username: String,
    /// 邮箱。
    pub email: Option<String>,
    /// 是否管理员。
    pub is_admin: bool,
    /// 是否已禁用。
    pub is_disabled: bool,
    /// 头像。
    pub avatar: AvatarView,
    /// 创建时间。
    pub created_at: String,
    /// 拥有的仓库数量。
    pub repository_count: usize,
}
