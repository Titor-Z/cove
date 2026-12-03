//! 会话模型。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::AppError;

/// 登录会话持久化模型。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    /// 会话 ID，随机生成并写入 Cookie。
    #[serde(rename = "_id")]
    pub id: String,
    /// 所属用户。
    pub user_id: String,
    /// 创建时间。
    pub created_at: String,
    /// 过期时间。
    pub expires_at: String,
}

impl Session {
    /// 转换为数据库文档。
    pub fn to_document(&self) -> Result<nodblite::Document, AppError> {
        let value = serde_json::to_value(self)?;
        Ok(nodblite::Document::from_value(value)?)
    }

    /// 从数据库文档转换。
    pub fn from_document(map: Map<String, Value>) -> Result<Self, AppError> {
        Ok(serde_json::from_value(Value::Object(map))?)
    }
}
