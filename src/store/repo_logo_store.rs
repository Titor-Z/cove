//! 项目 LOGO 上传图片集合的数据访问。

use std::sync::Arc;

use nodblite::{Database, query::Update};
use serde_json::json;

use crate::{error::AppError, models::RepoLogo};

/// LOGO 集合名称。
const COLLECTION: &str = "repo_logos";

/// 项目 LOGO 数据访问对象。
pub struct RepoLogoStore {
    /// 共享数据库句柄。
    database: Arc<Database>,
}

impl RepoLogoStore {
    /// 创建 LOGO Store。
    pub fn new(database: Arc<Database>) -> Self {
        Self { database }
    }

    /// 按仓库 ID 查询 LOGO 图片。
    pub fn find_by_repo(&self, repo_id: &str) -> Result<Option<RepoLogo>, AppError> {
        self.database
            .get_by_id(COLLECTION, repo_id)?
            .map(RepoLogo::from_document)
            .transpose()
    }

    /// 写入或覆盖仓库 LOGO 图片。
    pub fn upsert(&self, logo: &RepoLogo) -> Result<(), AppError> {
        if self.database.get_by_id(COLLECTION, &logo.id)?.is_some() {
            let update = Update::from_value(&json!({
                "$set": {
                    "mime": logo.mime.clone(),
                    "data": logo.data.clone(),
                    "updated_at": logo.updated_at.clone(),
                }
            }))
            .map_err(|error| AppError::Internal(format!("LOGO 更新解析失败: {error}")))?;
            self.database.update_by_id(COLLECTION, &logo.id, &update)?;
            return Ok(());
        }

        let mut document = logo.to_document()?;
        self.database.insert(COLLECTION, &mut document)?;
        Ok(())
    }

    /// 删除仓库 LOGO 图片。
    pub fn delete_for_repo(&self, repo_id: &str) -> Result<(), AppError> {
        self.database.delete_by_id(COLLECTION, repo_id)?;
        Ok(())
    }
}
