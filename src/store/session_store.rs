//! 会话集合的数据访问。

use std::sync::Arc;

use nodblite::Database;
use serde_json::json;

use super::parse_filter;
use crate::{error::AppError, models::Session};

/// 会话集合名称。
const COLLECTION: &str = "sessions";

/// 会话数据访问对象。
pub struct SessionStore {
    /// 共享数据库句柄。
    database: Arc<Database>,
}

impl SessionStore {
    /// 创建会话 Store。
    pub fn new(database: Arc<Database>) -> Self {
        Self { database }
    }

    /// 插入会话。
    pub fn insert(&self, session: &Session) -> Result<(), AppError> {
        let mut document = session.to_document()?;
        self.database.insert(COLLECTION, &mut document)?;
        Ok(())
    }

    /// 按会话 ID 查询。
    pub fn find_by_id(&self, id: &str) -> Result<Option<Session>, AppError> {
        self.database
            .get_by_id(COLLECTION, id)?
            .map(Session::from_document)
            .transpose()
    }

    /// 删除会话。
    pub fn delete(&self, id: &str) -> Result<bool, AppError> {
        Ok(self.database.delete_by_id(COLLECTION, id)?)
    }

    /// 删除指定用户的全部会话。
    pub fn delete_for_user(&self, user_id: &str) -> Result<usize, AppError> {
        let filter = parse_filter(json!({ "user_id": user_id }))?;
        Ok(self.database.delete(COLLECTION, &filter)?)
    }
}
