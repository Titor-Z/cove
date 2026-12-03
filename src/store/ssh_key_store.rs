//! SSH 公钥集合的数据访问。

use std::sync::Arc;

use nodblite::{Database, query::Update};
use serde_json::json;

use super::parse_filter;
use crate::{error::AppError, models::SshKey};

/// SSH 公钥集合名称。
const COLLECTION: &str = "ssh_keys";

/// SSH 公钥数据访问对象。
pub struct SshKeyStore {
    /// 共享数据库句柄。
    database: Arc<Database>,
}

impl SshKeyStore {
    /// 创建 SSH 公钥 Store。
    pub fn new(database: Arc<Database>) -> Self {
        Self { database }
    }

    /// 插入公钥。
    pub fn insert(&self, key: &SshKey) -> Result<(), AppError> {
        let mut document = key.to_document()?;
        self.database.insert(COLLECTION, &mut document)?;
        Ok(())
    }

    /// 列出用户全部公钥，按创建时间倒序。
    pub fn list_for_user(&self, user_id: &str) -> Result<Vec<SshKey>, AppError> {
        let filter = parse_filter(json!({ "user_id": user_id }))?;
        let mut keys: Vec<SshKey> = self
            .database
            .find(COLLECTION, &filter)?
            .into_iter()
            .map(SshKey::from_document)
            .collect::<Result<_, _>>()?;
        keys.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        Ok(keys)
    }

    /// 按指纹查询公钥。
    pub fn find_by_fingerprint(&self, fingerprint: &str) -> Result<Option<SshKey>, AppError> {
        let filter = parse_filter(json!({ "fingerprint": fingerprint }))?;
        self.database
            .find(COLLECTION, &filter)?
            .into_iter()
            .next()
            .map(SshKey::from_document)
            .transpose()
    }

    /// 判断指纹是否已存在。
    pub fn exists_by_fingerprint(&self, fingerprint: &str) -> Result<bool, AppError> {
        let filter = parse_filter(json!({ "fingerprint": fingerprint }))?;
        Ok(self.database.count(COLLECTION, &filter)? > 0)
    }

    /// 删除用户自己的公钥。
    pub fn delete_for_user(&self, id: &str, user_id: &str) -> Result<bool, AppError> {
        let filter = parse_filter(json!({ "_id": id, "user_id": user_id }))?;
        Ok(self.database.delete(COLLECTION, &filter)? > 0)
    }

    /// 记录一次公钥使用时间。
    pub fn touch_last_used(&self, id: &str, now: &str) -> Result<(), AppError> {
        let update = Update::from_value(&json!({
            "$set": { "last_used_at": now }
        }))
        .map_err(|error| AppError::Internal(format!("SSH 公钥更新解析失败: {error}")))?;
        self.database.update_by_id(COLLECTION, id, &update)?;
        Ok(())
    }
}
