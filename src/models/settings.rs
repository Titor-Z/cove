//! 站点设置模型。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{error::AppError, models::Visibility};

/// 设置文档固定主键。
pub const SETTINGS_ID: &str = "system";

/// 站点持久化设置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSettings {
    /// 主键。
    #[serde(rename = "_id")]
    pub id: String,
    /// 是否允许新用户注册。
    pub registration_enabled: bool,
    /// 新建仓库的默认可见性。
    pub default_visibility: Visibility,
    /// 更新时间，RFC3339。
    pub updated_at: String,
}

impl Default for SystemSettings {
    fn default() -> Self {
        Self {
            id: SETTINGS_ID.to_string(),
            registration_enabled: true,
            default_visibility: Visibility::Private,
            updated_at: String::new(),
        }
    }
}

impl SystemSettings {
    /// 从数据库文档转换。
    pub fn from_document(map: Map<String, Value>) -> Result<Self, AppError> {
        Ok(serde_json::from_value(Value::Object(map))?)
    }

    /// 转换为对外视图。
    pub fn view(&self) -> SettingsView {
        SettingsView {
            registration_enabled: self.registration_enabled,
            default_visibility: self.default_visibility,
        }
    }
}

/// 公开的站点信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaView {
    /// 是否允许注册。
    pub registration_enabled: bool,
    /// 新建仓库默认可见性。
    pub default_visibility: Visibility,
    /// 是否启用 SSH 传输。
    pub ssh_enabled: bool,
    /// SSH clone 基地址，例如 `ssh://git@example.com:2222`。
    pub ssh_url: Option<String>,
    /// 当前版本号。
    pub version: String,
}

/// 管理员可见的站点设置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsView {
    /// 是否允许注册。
    pub registration_enabled: bool,
    /// 新建仓库默认可见性。
    pub default_visibility: Visibility,
}
