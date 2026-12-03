//! 管理员服务。
//!
//! 汇总实例级统计、用户状态管理与仓库管理，并记录管理员操作审计。
//! 所有方法均假设调用方已完成管理员身份校验。

use std::{collections::HashMap, sync::Arc};

use nodblite::{document::ObjectId, query::Update};
use serde_json::{Value, json};

use crate::{
    error::AppError,
    models::{
        AdminOverview, AdminUserView, AuditLog, AuditLogView, RepositoryView, SettingsView, User,
        UserView, Visibility,
    },
    store::{AuditStore, RepositoryStore, SessionStore, SettingsStore, TokenStore, UserStore},
    util::now_rfc3339,
};

use super::RepoService;

/// 管理员修改用户的输入参数。
#[derive(Debug, Clone, Default)]
pub struct AdminUserUpdate {
    /// 目标管理员状态，`None` 表示不修改。
    pub is_admin: Option<bool>,
    /// 目标禁用状态，`None` 表示不修改。
    pub is_disabled: Option<bool>,
}

/// 管理员修改站点设置的输入参数。
#[derive(Debug, Clone, Default)]
pub struct AdminSettingsUpdate {
    /// 是否允许注册，`None` 表示不修改。
    pub registration_enabled: Option<bool>,
    /// 默认仓库可见性，`None` 表示不修改。
    pub default_visibility: Option<Visibility>,
}

/// 管理员服务。
pub struct AdminService {
    /// 用户数据访问。
    users: Arc<UserStore>,
    /// 仓库数据访问。
    repositories: Arc<RepositoryStore>,
    /// Token 数据访问。
    tokens: Arc<TokenStore>,
    /// 会话数据访问。
    sessions: Arc<SessionStore>,
    /// 站点设置数据访问。
    settings: Arc<SettingsStore>,
    /// 审计日志数据访问。
    audits: Arc<AuditStore>,
    /// 仓库生命周期服务。
    repos: Arc<RepoService>,
}

impl AdminService {
    /// 创建管理员服务。
    pub fn new(
        users: Arc<UserStore>,
        repositories: Arc<RepositoryStore>,
        tokens: Arc<TokenStore>,
        sessions: Arc<SessionStore>,
        settings: Arc<SettingsStore>,
        audits: Arc<AuditStore>,
        repos: Arc<RepoService>,
    ) -> Self {
        Self {
            users,
            repositories,
            tokens,
            sessions,
            settings,
            audits,
            repos,
        }
    }

    /// 生成实例概览统计。
    pub fn overview(&self) -> Result<AdminOverview, AppError> {
        let users = self.users.list_all()?;
        let repositories = self.repositories.list_all()?;

        let admins = users.iter().filter(|user| user.is_admin).count();
        let disabled_users = users.iter().filter(|user| user.is_disabled).count();
        let public_repositories = repositories
            .iter()
            .filter(|repository| repository.visibility == Visibility::Public)
            .count();

        Ok(AdminOverview {
            users: users.len(),
            admins,
            disabled_users,
            repositories: repositories.len(),
            public_repositories,
            private_repositories: repositories.len() - public_repositories,
            tokens: self.tokens.count()?,
        })
    }

    /// 读取站点设置。
    pub fn settings(&self) -> Result<SettingsView, AppError> {
        Ok(self.settings.get()?.view())
    }

    /// 修改站点设置并记录审计。
    pub fn update_settings(
        &self,
        actor: &User,
        input: AdminSettingsUpdate,
    ) -> Result<SettingsView, AppError> {
        let mut current = self.settings.get()?;
        let mut details = Vec::new();

        if let Some(value) = input.registration_enabled
            && value != current.registration_enabled
        {
            current.registration_enabled = value;
            details.push(match value {
                true => "开放注册".to_string(),
                false => "关闭注册".to_string(),
            });
        }

        if let Some(value) = input.default_visibility
            && value != current.default_visibility
        {
            current.default_visibility = value;
            details.push(format!(
                "默认仓库可见性设为{}",
                match value {
                    Visibility::Public => "公开",
                    Visibility::Private => "私有",
                }
            ));
        }

        if details.is_empty() {
            return Ok(current.view());
        }

        current.updated_at = now_rfc3339();
        self.settings.save(&current)?;
        self.record(actor, "settings.update", "system", details.join("；"));
        Ok(current.view())
    }

    /// 列出全部用户，并附带各自仓库数量。
    pub fn list_users(&self) -> Result<Vec<AdminUserView>, AppError> {
        let mut counts: HashMap<String, usize> = HashMap::new();
        for repository in self.repositories.list_all()? {
            *counts.entry(repository.owner).or_default() += 1;
        }

        let users = self.users.list_all()?;
        Ok(users
            .into_iter()
            .map(|user| {
                let avatar = user.avatar.view(&user.username);
                AdminUserView {
                    repository_count: counts.get(&user.username).copied().unwrap_or(0),
                    id: user.id,
                    username: user.username,
                    email: user.email,
                    is_admin: user.is_admin,
                    is_disabled: user.is_disabled,
                    avatar,
                    created_at: user.created_at,
                }
            })
            .collect())
    }

    /// 修改用户的管理员状态或禁用状态。
    pub fn update_user(
        &self,
        actor: &User,
        target_id: &str,
        input: AdminUserUpdate,
    ) -> Result<UserView, AppError> {
        let target = self
            .users
            .find_by_id(target_id)?
            .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))?;
        let changes = Self::collect_changes(actor, &target, &input)?;

        if changes.is_empty() {
            return Ok(target.view());
        }

        let mut values = serde_json::Map::new();
        for change in &changes {
            values.insert(change.field.to_string(), json!(change.value));
        }

        let update = Update::from_value(&json!({ "$set": Value::Object(values) }))
            .map_err(|error| AppError::Internal(format!("用户更新解析失败: {error}")))?;
        self.users.update_by_id(&target.id, &update)?;

        // 禁用账号时清除全部会话，避免启用后旧会话重新生效。
        if changes
            .iter()
            .any(|change| change.field == "is_disabled" && change.value)
        {
            self.sessions.delete_for_user(&target.id)?;
        }

        for change in &changes {
            self.record(
                actor,
                change.action,
                &target.username,
                change.detail(&target.username),
            );
        }

        self.users
            .find_by_id(&target.id)?
            .map(|user| user.view())
            .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))
    }

    /// 列出全部仓库。
    pub fn list_repos(&self, base_url: &str) -> Result<Vec<RepositoryView>, AppError> {
        Ok(self
            .repositories
            .list_all()?
            .iter()
            .map(|repository| repository.view(base_url))
            .collect())
    }

    /// 删除任意用户的仓库。
    pub fn delete_repo(&self, actor: &User, owner: &str, name: &str) -> Result<(), AppError> {
        let repository = self.repos.find(owner, name)?;
        let visibility = match repository.visibility {
            Visibility::Public => "公开",
            Visibility::Private => "私有",
        };
        let target = format!("{}/{}", repository.owner, repository.name);

        self.repos.delete(&repository)?;
        self.record(
            actor,
            "repo.delete",
            &target,
            format!("删除{visibility}仓库 {target}"),
        );
        Ok(())
    }

    /// 查询最近的审计日志。
    pub fn list_audit(&self, limit: usize) -> Result<Vec<AuditLogView>, AppError> {
        let limit = limit.clamp(1, 200);
        Ok(self
            .audits
            .list_recent(limit)?
            .iter()
            .map(|log| log.view())
            .collect())
    }

    /// 校验并收集需要执行的变更。
    fn collect_changes(
        actor: &User,
        target: &User,
        input: &AdminUserUpdate,
    ) -> Result<Vec<UserChange>, AppError> {
        let mut changes = Vec::new();
        let is_self = actor.id == target.id;

        if let Some(value) = input.is_admin
            && value != target.is_admin
        {
            if is_self && !value {
                return Err(AppError::BadRequest("不能取消自己的管理员权限".to_string()));
            }
            changes.push(UserChange {
                field: "is_admin",
                value,
                action: match value {
                    true => "user.promote",
                    false => "user.demote",
                },
                verb: match value {
                    true => "将用户设为管理员",
                    false => "取消用户的管理员权限",
                },
            });
        }

        if let Some(value) = input.is_disabled
            && value != target.is_disabled
        {
            if is_self && value {
                return Err(AppError::BadRequest("不能禁用自己的账号".to_string()));
            }
            changes.push(UserChange {
                field: "is_disabled",
                value,
                action: match value {
                    true => "user.disable",
                    false => "user.enable",
                },
                verb: match value {
                    true => "禁用用户",
                    false => "启用用户",
                },
            });
        }

        Ok(changes)
    }

    /// 写入一条审计日志；失败时只记录告警，不影响主流程。
    fn record(&self, actor: &User, action: &str, target: &str, detail: String) {
        let log = AuditLog {
            id: ObjectId::generate(),
            actor: actor.username.clone(),
            action: action.to_string(),
            target: target.to_string(),
            detail,
            created_at: now_rfc3339(),
        };

        if let Err(error) = self.audits.insert(&log) {
            tracing::warn!(error = %error, "写入审计日志失败");
        }
    }
}

/// 单个用户变更描述。
struct UserChange {
    /// 数据库字段名。
    field: &'static str,
    /// 目标值。
    value: bool,
    /// 审计动作。
    action: &'static str,
    /// 审计说明中的动词。
    verb: &'static str,
}

impl UserChange {
    /// 生成可读的审计说明。
    fn detail(&self, username: &str) -> String {
        format!("{}{}", self.verb, username)
    }
}
