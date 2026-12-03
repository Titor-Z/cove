//! 用户集合的数据访问。

use std::sync::Arc;

use nodblite::Database;
use serde_json::json;

use super::parse_filter;
use crate::{error::AppError, models::User};

/// 用户集合名称。
const COLLECTION: &str = "users";

/// 用户数据访问对象。
pub struct UserStore {
    /// 共享数据库句柄。
    database: Arc<Database>,
}

impl UserStore {
    /// 创建用户 Store。
    pub fn new(database: Arc<Database>) -> Self {
        Self { database }
    }

    /// 插入新用户。
    pub fn insert(&self, user: &User) -> Result<(), AppError> {
        let mut document = user.to_document()?;
        self.database.insert(COLLECTION, &mut document)?;
        Ok(())
    }

    /// 按用户名查询用户。
    pub fn find_by_username(&self, username: &str) -> Result<Option<User>, AppError> {
        self.find_one(json!({ "username": username }))
    }

    /// 按主键查询用户。
    pub fn find_by_id(&self, id: &str) -> Result<Option<User>, AppError> {
        self.database
            .get_by_id(COLLECTION, id)?
            .map(User::from_document)
            .transpose()
    }

    /// 查询全部用户，按创建时间倒序。
    pub fn list_all(&self) -> Result<Vec<User>, AppError> {
        let filter = parse_filter(json!({}))?;
        let mut users: Vec<User> = self
            .database
            .find(COLLECTION, &filter)?
            .into_iter()
            .map(User::from_document)
            .collect::<Result<_, _>>()?;
        users.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        Ok(users)
    }

    /// 按主键更新用户文档。
    pub fn update_by_id(&self, id: &str, update: &nodblite::query::Update) -> Result<(), AppError> {
        self.database.update_by_id(COLLECTION, id, update)?;
        Ok(())
    }

    /// 判断用户名是否已存在。
    pub fn exists_by_username(&self, username: &str) -> Result<bool, AppError> {
        let filter = parse_filter(json!({ "username": username }))?;
        Ok(self.database.count(COLLECTION, &filter)? > 0)
    }

    /// 统计用户总数，用于判断首位注册用户是否成为管理员。
    pub fn count(&self) -> Result<usize, AppError> {
        let filter = parse_filter(json!({}))?;
        Ok(self.database.count(COLLECTION, &filter)?)
    }

    /// 按过滤器查询单条用户。
    fn find_one(&self, filter_value: serde_json::Value) -> Result<Option<User>, AppError> {
        let filter = parse_filter(filter_value)?;
        self.database
            .find(COLLECTION, &filter)?
            .into_iter()
            .next()
            .map(User::from_document)
            .transpose()
    }
}
