//! 审计日志集合的数据访问。

use std::sync::Arc;

use nodblite::Database;
use serde_json::json;

use super::parse_filter;
use crate::{error::AppError, models::AuditLog};

/// 审计日志集合名称。
const COLLECTION: &str = "audit_logs";

/// 审计日志数据访问对象。
pub struct AuditStore {
    /// 共享数据库句柄。
    database: Arc<Database>,
}

impl AuditStore {
    /// 创建审计日志 Store。
    pub fn new(database: Arc<Database>) -> Self {
        Self { database }
    }

    /// 插入一条审计日志。
    pub fn insert(&self, log: &AuditLog) -> Result<(), AppError> {
        let mut document = log.to_document()?;
        self.database.insert(COLLECTION, &mut document)?;
        Ok(())
    }

    /// 查询最近的审计日志，按时间倒序。
    pub fn list_recent(&self, limit: usize) -> Result<Vec<AuditLog>, AppError> {
        let filter = parse_filter(json!({}))?;
        let mut logs: Vec<AuditLog> = self
            .database
            .find(COLLECTION, &filter)?
            .into_iter()
            .map(AuditLog::from_document)
            .collect::<Result<_, _>>()?;
        logs.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        logs.truncate(limit);
        Ok(logs)
    }
}
