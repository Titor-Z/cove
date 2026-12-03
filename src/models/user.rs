//! 用户模型。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{
    error::AppError,
    models::{Avatar, AvatarView},
};

/// 界面主题偏好。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// 跟随系统。
    #[default]
    Auto,
    /// 始终亮色。
    Light,
    /// 始终暗色。
    Dark,
}

/// 用户持久化模型。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    /// 主键，由 nodblite 生成。
    #[serde(rename = "_id")]
    pub id: String,
    /// 登录名，统一小写，全局唯一。
    pub username: String,
    /// 邮箱，可选。
    #[serde(default)]
    pub email: Option<String>,
    /// Argon2 口令哈希，禁止对外输出。
    pub password_hash: String,
    /// 是否为管理员。
    #[serde(default)]
    pub is_admin: bool,
    /// 是否已被禁用。禁用后无法登录，现有会话与 Token 失效。
    #[serde(default)]
    pub is_disabled: bool,
    /// 头像配置。
    #[serde(default)]
    pub avatar: Avatar,
    /// 界面主题偏好，随账号跨设备同步。
    #[serde(default)]
    pub theme: Theme,
    /// 创建时间，RFC3339。
    pub created_at: String,
}

impl User {
    /// 转换为数据库文档。
    pub fn to_document(&self) -> Result<nodblite::Document, AppError> {
        let value = serde_json::to_value(self)?;
        Ok(nodblite::Document::from_value(value)?)
    }

    /// 从数据库文档转换。
    pub fn from_document(map: Map<String, Value>) -> Result<Self, AppError> {
        Ok(serde_json::from_value(Value::Object(map))?)
    }

    /// 转换为对外视图，剔除口令哈希。
    pub fn view(&self) -> UserView {
        UserView {
            id: self.id.clone(),
            username: self.username.clone(),
            email: self.email.clone(),
            is_admin: self.is_admin,
            is_disabled: self.is_disabled,
            avatar: self.avatar.view(&self.username),
            theme: self.theme,
            created_at: self.created_at.clone(),
        }
    }
}

/// 用户对外视图。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserView {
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
    /// 界面主题偏好。
    pub theme: Theme,
    /// 创建时间。
    pub created_at: String,
}
