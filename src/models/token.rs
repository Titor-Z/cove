//! 个人访问 Token 模型。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::AppError;

/// Token 持久化模型。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiToken {
    /// 主键。
    #[serde(rename = "_id")]
    pub id: String,
    /// 所属用户。
    pub user_id: String,
    /// Token 名称，便于用户区分用途。
    pub name: String,
    /// Token 的 SHA-256 摘要，禁止对外输出。
    pub token_hash: String,
    /// 明文前缀，便于用户在列表中识别。
    pub prefix: String,
    /// 创建时间。
    pub created_at: String,
    /// 最后使用时间。
    #[serde(default)]
    pub last_used_at: Option<String>,
    /// 过期时间，`None` 表示长期有效。
    #[serde(default)]
    pub expires_at: Option<String>,
}

impl ApiToken {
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
    pub fn view(&self) -> TokenView {
        TokenView {
            id: self.id.clone(),
            name: self.name.clone(),
            prefix: self.prefix.clone(),
            created_at: self.created_at.clone(),
            last_used_at: self.last_used_at.clone(),
            expires_at: self.expires_at.clone(),
        }
    }
}

/// Token 对外视图。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenView {
    /// 主键。
    pub id: String,
    /// 名称。
    pub name: String,
    /// 明文前缀。
    pub prefix: String,
    /// 创建时间。
    pub created_at: String,
    /// 最后使用时间。
    pub last_used_at: Option<String>,
    /// 过期时间。
    pub expires_at: Option<String>,
}
