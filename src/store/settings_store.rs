//! 站点设置集合的数据访问。

use std::sync::Arc;

use nodblite::{Database, query::Update};
use serde_json::json;

use super::parse_filter;
use crate::{
    error::AppError,
    models::{SETTINGS_ID, SystemSettings},
};

/// 设置集合名称。
const COLLECTION: &str = "settings";

/// 站点设置数据访问对象。
pub struct SettingsStore {
    /// 共享数据库句柄。
    database: Arc<Database>,
}

impl SettingsStore {
    /// 创建设置 Store。
    pub fn new(database: Arc<Database>) -> Self {
        Self { database }
    }

    /// 读取设置，不存在时返回默认值。
    pub fn get(&self) -> Result<SystemSettings, AppError> {
        self.database
            .get_by_id(COLLECTION, SETTINGS_ID)?
            .map(SystemSettings::from_document)
            .transpose()
            .map(|settings| settings.unwrap_or_default())
    }

    /// 保存设置。
    pub fn save(&self, settings: &SystemSettings) -> Result<(), AppError> {
        let filter = parse_filter(json!({ "_id": SETTINGS_ID }))?;
        let update = Update::from_value(&json!({
            "$set": {
                "registration_enabled": settings.registration_enabled,
                "default_visibility": settings.default_visibility,
                "updated_at": settings.updated_at.clone(),
            }
        }))
        .map_err(|error| AppError::Internal(format!("设置更新解析失败: {error}")))?;

        self.database
            .update_or_insert(COLLECTION, &filter, &update)?;
        Ok(())
    }
}
