//! 用户提交邮箱集合的数据访问。

use std::sync::Arc;

use nodblite::{Database, query::Update};
use serde_json::json;

use super::parse_filter;
use crate::{error::AppError, models::UserEmail};

/// 用户邮箱集合名称。
const COLLECTION: &str = "user_emails";

/// 用户邮箱数据访问对象。
pub struct UserEmailStore {
    /// 共享数据库句柄。
    database: Arc<Database>,
}

impl UserEmailStore {
    /// 创建用户邮箱 Store。
    pub fn new(database: Arc<Database>) -> Self {
        Self { database }
    }

    /// 插入邮箱绑定。
    pub fn insert(&self, binding: &UserEmail) -> Result<(), AppError> {
        let mut document = binding.to_document()?;
        self.database.insert(COLLECTION, &mut document)?;
        Ok(())
    }

    /// 按邮箱查询绑定关系。
    pub fn find_by_email(&self, email: &str) -> Result<Option<UserEmail>, AppError> {
        let filter = parse_filter(json!({ "email": email }))?;
        self.database
            .find(COLLECTION, &filter)?
            .into_iter()
            .next()
            .map(UserEmail::from_document)
            .transpose()
    }

    /// 批量按邮箱查询绑定关系，邮箱数量较小，逐条查询即可。
    pub fn find_by_emails(&self, emails: &[String]) -> Result<Vec<UserEmail>, AppError> {
        let mut bindings = Vec::new();
        for email in emails {
            if let Some(binding) = self.find_by_email(email)? {
                bindings.push(binding);
            }
        }
        Ok(bindings)
    }

    /// 列出用户全部邮箱，主邮箱在前，其余按绑定时间正序。
    pub fn list_for_user(&self, user_id: &str) -> Result<Vec<UserEmail>, AppError> {
        let filter = parse_filter(json!({ "user_id": user_id }))?;
        let mut emails: Vec<UserEmail> = self
            .database
            .find(COLLECTION, &filter)?
            .into_iter()
            .map(UserEmail::from_document)
            .collect::<Result<_, _>>()?;
        emails.sort_by(|left, right| {
            right
                .is_primary
                .cmp(&left.is_primary)
                .then_with(|| left.created_at.cmp(&right.created_at))
        });
        Ok(emails)
    }

    /// 统计用户已绑定的邮箱数量。
    pub fn count_for_user(&self, user_id: &str) -> Result<usize, AppError> {
        let filter = parse_filter(json!({ "user_id": user_id }))?;
        Ok(self.database.count(COLLECTION, &filter)?)
    }

    /// 删除用户自己的邮箱。
    pub fn delete_for_user(&self, id: &str, user_id: &str) -> Result<bool, AppError> {
        let filter = parse_filter(json!({ "_id": id, "user_id": user_id }))?;
        Ok(self.database.delete(COLLECTION, &filter)? > 0)
    }

    /// 设置或取消主邮箱标记。
    pub fn update_primary(&self, id: &str, is_primary: bool) -> Result<(), AppError> {
        let update = Update::from_value(&json!({ "$set": { "is_primary": is_primary } }))
            .map_err(|error| AppError::Internal(format!("邮箱更新解析失败: {error}")))?;
        self.database.update_by_id(COLLECTION, id, &update)?;
        Ok(())
    }
}
