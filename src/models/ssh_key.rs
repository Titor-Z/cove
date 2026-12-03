//! SSH 公钥模型。
//!
//! 公钥只用于 SSH 传输认证，不参与 HTTP Token 鉴权。
//! 指纹使用 OpenSSH 的 SHA256 形式（`SHA256:...`），全局唯一。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::AppError;

/// SSH 公钥持久化模型。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshKey {
    /// 主键。
    #[serde(rename = "_id")]
    pub id: String,
    /// 所属用户主键。
    pub user_id: String,
    /// 用户给公钥起的名称。
    pub name: String,
    /// 规范化后的 OpenSSH 公钥文本。
    pub public_key: String,
    /// SHA256 指纹。
    pub fingerprint: String,
    /// 算法名称，例如 `ssh-ed25519`。
    pub key_type: String,
    /// 创建时间。
    pub created_at: String,
    /// 最近一次用于 SSH 认证的时间。
    #[serde(default)]
    pub last_used_at: Option<String>,
}

impl SshKey {
    /// 转换为数据库文档。
    pub fn to_document(&self) -> Result<nodblite::Document, AppError> {
        let value = serde_json::to_value(self)?;
        Ok(nodblite::Document::from_value(value)?)
    }

    /// 从数据库文档转换。
    pub fn from_document(map: Map<String, Value>) -> Result<Self, AppError> {
        Ok(serde_json::from_value(Value::Object(map))?)
    }

    /// 转换为对外视图。
    pub fn view(&self) -> SshKeyView {
        SshKeyView {
            id: self.id.clone(),
            name: self.name.clone(),
            public_key: self.public_key.clone(),
            fingerprint: self.fingerprint.clone(),
            key_type: self.key_type.clone(),
            created_at: self.created_at.clone(),
            last_used_at: self.last_used_at.clone(),
        }
    }
}

/// SSH 公钥对外视图。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshKeyView {
    /// 主键。
    pub id: String,
    /// 名称。
    pub name: String,
    /// OpenSSH 公钥文本。
    pub public_key: String,
    /// SHA256 指纹。
    pub fingerprint: String,
    /// 算法名称。
    pub key_type: String,
    /// 创建时间。
    pub created_at: String,
    /// 最近使用时间。
    pub last_used_at: Option<String>,
}
