//! 仓库集合的数据访问。

use std::sync::Arc;

use nodblite::{Database, query::Update};
use serde_json::json;

use super::parse_filter;
use crate::{error::AppError, models::Repository};

/// 仓库集合名称。
const COLLECTION: &str = "repositories";

/// 仓库数据访问对象。
pub struct RepositoryStore {
    /// 共享数据库句柄。
    database: Arc<Database>,
}

impl RepositoryStore {
    /// 创建仓库 Store。
    pub fn new(database: Arc<Database>) -> Self {
        Self { database }
    }

    /// 插入仓库。
    pub fn insert(&self, repository: &Repository) -> Result<(), AppError> {
        let mut document = repository.to_document()?;
        self.database.insert(COLLECTION, &mut document)?;
        Ok(())
    }

    /// 按所有者与仓库名查询。
    pub fn find_by_owner_and_name(
        &self,
        owner: &str,
        name: &str,
    ) -> Result<Option<Repository>, AppError> {
        let filter = parse_filter(json!({ "owner": owner, "name": name }))?;
        self.database
            .find(COLLECTION, &filter)?
            .into_iter()
            .next()
            .map(Repository::from_document)
            .transpose()
    }

    /// 查询全部仓库，按更新时间倒序。
    pub fn list_all(&self) -> Result<Vec<Repository>, AppError> {
        self.find_many(json!({}))
    }

    /// 查询指定用户可见的仓库。
    ///
    /// 公开仓库对所有人可见；私有仓库仅所有者可见。
    pub fn list_visible(&self, username: Option<&str>) -> Result<Vec<Repository>, AppError> {
        let filter = match username {
            Some(owner) => json!({
                "$or": [
                    { "visibility": "public" },
                    { "owner": owner }
                ]
            }),
            None => json!({ "visibility": "public" }),
        };
        self.find_many(filter)
    }

    /// 查询指定所有者的全部仓库。
    pub fn list_by_owner(&self, owner: &str) -> Result<Vec<Repository>, AppError> {
        self.find_many(json!({ "owner": owner }))
    }

    /// 按主键更新仓库文档。
    pub fn update_by_id(&self, id: &str, update: &Update) -> Result<(), AppError> {
        self.database.update_by_id(COLLECTION, id, update)?;
        Ok(())
    }

    /// 删除仓库文档。
    pub fn delete(&self, id: &str) -> Result<(), AppError> {
        self.database.delete_by_id(COLLECTION, id)?;
        Ok(())
    }

    /// 按过滤器查询仓库并按更新时间倒序排序。
    fn find_many(&self, filter_value: serde_json::Value) -> Result<Vec<Repository>, AppError> {
        let filter = parse_filter(filter_value)?;
        let mut repositories: Vec<Repository> = self
            .database
            .find(COLLECTION, &filter)?
            .into_iter()
            .map(Repository::from_document)
            .collect::<Result<_, _>>()?;

        repositories.sort_by(|left, right| right.updated_at.cmp(&left.updated_at));
        Ok(repositories)
    }
}
