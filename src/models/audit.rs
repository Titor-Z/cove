//! 审计日志模型。
//!
//! 只记录管理员的关键操作，供追溯使用；不保存口令、Token 等敏感信息。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::AppError;

/// 审计日志持久化模型。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    /// 主键，由 nodblite 生成。
    #[serde(rename = "_id")]
    pub id: String,
    /// 操作者用户名。
    pub actor: String,
    /// 操作类型，例如 `user.promote`。
    pub action: String,
    /// 操作对象，例如用户名或 `owner/repo`。
    pub target: String,
    /// 可读的操作说明。
    pub detail: String,
    /// 创建时间，RFC3339。
    pub created_at: String,
}

impl AuditLog {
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
    pub fn view(&self) -> AuditLogView {
        AuditLogView {
            id: self.id.clone(),
            actor: self.actor.clone(),
            action: self.action.clone(),
            target: self.target.clone(),
            detail: self.detail.clone(),
            created_at: self.created_at.clone(),
        }
    }
}

/// 审计日志对外视图。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogView {
    /// 主键。
    pub id: String,
    /// 操作者用户名。
    pub actor: String,
    /// 操作类型。
    pub action: String,
    /// 操作对象。
    pub target: String,
    /// 操作说明。
    pub detail: String,
    /// 创建时间。
    pub created_at: String,
}
