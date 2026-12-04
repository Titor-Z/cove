//! 用户提交邮箱模型。
//!
//! 一个用户可以绑定多个邮箱，一个邮箱只能属于一个账号。
//! 提交作者邮箱命中绑定关系后即可关联到对应账号。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::AppError;

/// 用户邮箱持久化模型。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserEmail {
    /// 主键，由 nodblite 生成。
    #[serde(rename = "_id")]
    pub id: String,
    /// 绑定的用户主键。
    pub user_id: String,
    /// 邮箱，小写归一后保存，全局唯一。
    pub email: String,
    /// 是否为主邮箱。
    #[serde(default)]
    pub is_primary: bool,
    /// 绑定时间，RFC3339。
    pub created_at: String,
}

impl UserEmail {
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
    pub fn view(&self) -> UserEmailView {
        UserEmailView {
            id: self.id.clone(),
            email: self.email.clone(),
            is_primary: self.is_primary,
        }
    }
}

/// 用户邮箱对外视图。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserEmailView {
    /// 绑定记录主键。
    pub id: String,
    /// 邮箱。
    pub email: String,
    /// 是否为主邮箱。
    pub is_primary: bool,
}
