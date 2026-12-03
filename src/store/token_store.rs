//! Token 集合的数据访问。

use std::sync::Arc;

use nodblite::{Database, query::Update};
use serde_json::json;

use super::parse_filter;
use crate::{error::AppError, models::ApiToken};

/// Token 集合名称。
const COLLECTION: &str = "tokens";

/// Token 数据访问对象。
pub struct TokenStore {
    /// 共享数据库句柄。
    database: Arc<Database>,
}

impl TokenStore {
    /// 创建 Token Store。
    pub fn new(database: Arc<Database>) -> Self {
        Self { database }
    }

    /// 插入 Token。
    pub fn insert(&self, token: &ApiToken) -> Result<(), AppError> {
        let mut document = token.to_document()?;
        self.database.insert(COLLECTION, &mut document)?;
        Ok(())
    }

    /// 按摘要查询 Token。
    pub fn find_by_hash(&self, token_hash: &str) -> Result<Option<ApiToken>, AppError> {
        let filter = parse_filter(json!({ "token_hash": token_hash }))?;
        self.database
            .find(COLLECTION, &filter)?
            .into_iter()
            .next()
            .map(ApiToken::from_document)
            .transpose()
    }

    /// 查询指定用户的全部 Token。
    pub fn list_for_user(&self, user_id: &str) -> Result<Vec<ApiToken>, AppError> {
        let filter = parse_filter(json!({ "user_id": user_id }))?;
        let mut tokens: Vec<ApiToken> = self
            .database
            .find(COLLECTION, &filter)?
            .into_iter()
            .map(ApiToken::from_document)
            .collect::<Result<_, _>>()?;
        tokens.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        Ok(tokens)
    }

    /// 统计全部 Token 数量。
    pub fn count(&self) -> Result<usize, AppError> {
        let filter = parse_filter(json!({}))?;
        Ok(self.database.count(COLLECTION, &filter)?)
    }

    /// 更新 Token 的最后使用时间。
    pub fn touch(&self, id: &str, used_at: &str) -> Result<(), AppError> {
        let update = Update::from_value(&json!({
            "$set": { "last_used_at": used_at }
        }))
        .map_err(|error| AppError::Internal(format!("Token 更新解析失败: {error}")))?;
        self.database.update_by_id(COLLECTION, id, &update)?;
        Ok(())
    }

    /// 删除指定用户的 Token。
    pub fn delete_for_user(&self, id: &str, user_id: &str) -> Result<bool, AppError> {
        let filter = parse_filter(json!({ "_id": id, "user_id": user_id }))?;
        let removed = self.database.find(COLLECTION, &filter)?;
        if removed.is_empty() {
            return Ok(false);
        }
        Ok(self.database.delete_by_id(COLLECTION, id)?)
    }
}
