//! 上传头像集合的数据访问。

use std::sync::Arc;

use nodblite::{Database, query::Update};
use serde_json::json;

use crate::{error::AppError, models::AvatarImage};

/// 头像集合名称。
const COLLECTION: &str = "avatars";

/// 上传头像数据访问对象。
pub struct AvatarStore {
    /// 共享数据库句柄。
    database: Arc<Database>,
}

impl AvatarStore {
    /// 创建头像 Store。
    pub fn new(database: Arc<Database>) -> Self {
        Self { database }
    }

    /// 按用户 ID 查询头像图片。
    pub fn find_by_user(&self, user_id: &str) -> Result<Option<AvatarImage>, AppError> {
        self.database
            .get_by_id(COLLECTION, user_id)?
            .map(AvatarImage::from_document)
            .transpose()
    }

    /// 写入或覆盖用户头像图片。
    pub fn upsert(&self, image: &AvatarImage) -> Result<(), AppError> {
        if self.database.get_by_id(COLLECTION, &image.id)?.is_some() {
            let update = Update::from_value(&json!({
                "$set": {
                    "mime": image.mime.clone(),
                    "data": image.data.clone(),
                    "updated_at": image.updated_at.clone(),
                }
            }))
            .map_err(|error| AppError::Internal(format!("头像更新解析失败: {error}")))?;
            self.database.update_by_id(COLLECTION, &image.id, &update)?;
            return Ok(());
        }

        let mut document = image.to_document()?;
        self.database.insert(COLLECTION, &mut document)?;
        Ok(())
    }

    /// 删除用户头像图片。
    pub fn delete_for_user(&self, user_id: &str) -> Result<(), AppError> {
        self.database.delete_by_id(COLLECTION, user_id)?;
        Ok(())
    }
}
