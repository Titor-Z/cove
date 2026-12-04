//! 发行集合的数据访问。

use std::sync::Arc;

use nodblite::{Database, query::Update};
use serde_json::json;

use super::parse_filter;
use crate::{error::AppError, models::Release};

/// 发行集合名称。
const COLLECTION: &str = "releases";

/// 发行数据访问对象。
pub struct ReleaseStore {
    /// 共享数据库句柄。
    database: Arc<Database>,
}

impl ReleaseStore {
    /// 创建发行 Store。
    pub fn new(database: Arc<Database>) -> Self {
        Self { database }
    }

    /// 插入发行。
    pub fn insert(&self, release: &Release) -> Result<(), AppError> {
        let mut document = release.to_document()?;
        self.database.insert(COLLECTION, &mut document)?;
        Ok(())
    }

    /// 列出仓库全部发行，按创建时间倒序。
    pub fn list_for_repo(&self, repo_id: &str) -> Result<Vec<Release>, AppError> {
        let filter = parse_filter(json!({ "repo_id": repo_id }))?;
        let mut releases: Vec<Release> = self
            .database
            .find(COLLECTION, &filter)?
            .into_iter()
            .map(Release::from_document)
            .collect::<Result<_, _>>()?;
        releases.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        Ok(releases)
    }

    /// 按仓库与标签查询发行。
    pub fn find_by_tag(&self, repo_id: &str, tag_name: &str) -> Result<Option<Release>, AppError> {
        let filter = parse_filter(json!({ "repo_id": repo_id, "tag_name": tag_name }))?;
        self.database
            .find(COLLECTION, &filter)?
            .into_iter()
            .next()
            .map(Release::from_document)
            .transpose()
    }

    /// 更新发行文档。
    pub fn update(&self, id: &str, update: &Update) -> Result<(), AppError> {
        self.database.update_by_id(COLLECTION, id, update)?;
        Ok(())
    }

    /// 删除发行文档。
    pub fn delete(&self, id: &str) -> Result<(), AppError> {
        self.database.delete_by_id(COLLECTION, id)?;
        Ok(())
    }

    /// 仓库删除时一并清理其发行。
    pub fn delete_for_repo(&self, repo_id: &str) -> Result<usize, AppError> {
        let filter = parse_filter(json!({ "repo_id": repo_id }))?;
        Ok(self.database.delete(COLLECTION, &filter)?)
    }
}
