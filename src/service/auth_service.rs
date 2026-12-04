//! 认证服务。
//!
//! 负责注册、登录、会话解析与个人访问 Token 的签发校验。
//! 口令哈希为 CPU 密集操作，调用方应通过 `spawn_blocking` 执行。

use std::sync::Arc;

use nodblite::query::Update;
use serde_json::json;

use russh::keys::{HashAlg, PublicKey};

use crate::{
    config::Config,
    error::AppError,
    models::{
        ApiToken, Avatar, AvatarImage, AvatarUpdate, Session, SshKey, SshKeyView, Theme, User,
        UserEmail, UserEmailView, UserView,
    },
    security::{PasswordCrypto, TokenCrypto},
    store::{AvatarStore, SessionStore, SettingsStore, SshKeyStore, TokenStore, UserEmailStore, UserStore},
    util::{is_expired, is_valid_email, normalize_email, now_plus_days_rfc3339, now_rfc3339},
};

/// 单个账号最多绑定的提交邮箱数量。
const MAX_EMAILS_PER_USER: usize = 10;

/// 认证服务。
pub struct AuthService {
    /// 用户数据访问。
    users: Arc<UserStore>,
    /// 会话数据访问。
    sessions: Arc<SessionStore>,
    /// Token 数据访问。
    tokens: Arc<TokenStore>,
    /// 站点设置数据访问。
    settings: Arc<SettingsStore>,
    /// 上传头像数据访问。
    avatars: Arc<AvatarStore>,
    /// SSH 公钥数据访问。
    ssh_keys: Arc<SshKeyStore>,
    /// 提交邮箱数据访问。
    emails: Arc<UserEmailStore>,
    /// 运行配置。
    config: Arc<Config>,
}

impl AuthService {
    /// 创建认证服务。
    pub fn new(
        users: Arc<UserStore>,
        sessions: Arc<SessionStore>,
        tokens: Arc<TokenStore>,
        settings: Arc<SettingsStore>,
        avatars: Arc<AvatarStore>,
        ssh_keys: Arc<SshKeyStore>,
        emails: Arc<UserEmailStore>,
        config: Arc<Config>,
    ) -> Self {
        Self {
            users,
            sessions,
            tokens,
            settings,
            avatars,
            ssh_keys,
            emails,
            config,
        }
    }

    /// 注册用户并自动创建登录会话。
    ///
    /// 返回用户与新的会话 ID。
    pub fn register(
        &self,
        username: &str,
        password: &str,
        email: Option<String>,
    ) -> Result<(User, String), AppError> {
        let normalized = Self::validate_username(username)?;
        Self::validate_password(password)?;

        // 首个用户始终允许注册，避免空实例被设置误锁。
        let user_count = self.users.count()?;
        if user_count > 0 && !self.settings.get()?.registration_enabled {
            return Err(AppError::RegistrationClosed);
        }

        if self.users.exists_by_username(&normalized)? {
            return Err(AppError::Conflict(format!("用户名 {normalized} 已被占用")));
        }

        // 邮箱统一小写归一；已被其他账号绑定则拒绝注册。
        let email = email
            .as_deref()
            .map(normalize_email)
            .filter(|email| !email.is_empty());
        if let Some(email) = email.as_deref()
            && self.emails.find_by_email(email)?.is_some()
        {
            return Err(AppError::Conflict(format!("邮箱 {email} 已被占用")));
        }

        let user = User {
            id: nodblite::document::ObjectId::generate(),
            username: normalized,
            email,
            password_hash: PasswordCrypto::hash(password)?,
            is_admin: user_count == 0,
            is_disabled: false,
            avatar: Avatar::Initials,
            theme: Theme::Auto,
            created_at: now_rfc3339(),
        };
        self.users.insert(&user)?;

        // 注册邮箱默认作为主邮箱。
        if let Some(email) = user.email.as_deref() {
            self.emails.insert(&UserEmail {
                id: nodblite::document::ObjectId::generate(),
                user_id: user.id.clone(),
                email: email.to_string(),
                is_primary: true,
                created_at: user.created_at.clone(),
            })?;
        }

        let session_id = self.create_session(&user.id)?;
        Ok((user, session_id))
    }

    /// 使用用户名与口令登录。
    ///
    /// 返回用户与新的会话 ID。
    pub fn login(&self, username: &str, password: &str) -> Result<(User, String), AppError> {
        let normalized = username.trim().to_ascii_lowercase();
        let user = self
            .users
            .find_by_username(&normalized)?
            .ok_or(AppError::Unauthorized)?;

        if !PasswordCrypto::verify(password, &user.password_hash) {
            return Err(AppError::Unauthorized);
        }

        if user.is_disabled {
            return Err(AppError::AccountDisabled);
        }

        let session_id = self.create_session(&user.id)?;
        Ok((user, session_id))
    }

    /// 注销会话。
    pub fn logout(&self, session_id: &str) -> Result<(), AppError> {
        self.sessions.delete(session_id)?;
        Ok(())
    }

    /// 根据会话 ID 解析当前用户。
    pub fn resolve_session(&self, session_id: &str) -> Result<Option<User>, AppError> {
        let session = match self.sessions.find_by_id(session_id)? {
            Some(session) => session,
            None => return Ok(None),
        };

        if is_expired(&session.expires_at) {
            self.sessions.delete(&session.id)?;
            return Ok(None);
        }

        let user = self.users.find_by_id(&session.user_id)?;
        if user.as_ref().is_some_and(|user| user.is_disabled) {
            // 账号被禁用后立即终止现有会话。
            self.sessions.delete(&session.id)?;
            return Ok(None);
        }

        Ok(user)
    }

    /// 签发个人访问 Token。
    ///
    /// 返回 Token 视图与明文。明文仅此一次返回。
    pub fn create_token(&self, user: &User, name: &str) -> Result<(ApiToken, String), AppError> {
        let token_name = name.trim();
        if token_name.is_empty() || token_name.chars().count() > 64 {
            return Err(AppError::BadRequest(
                "Token 名称长度必须在 1 到 64 个字符之间".to_string(),
            ));
        }

        let (plain, digest, prefix) = TokenCrypto::generate_token()?;
        let token = ApiToken {
            id: nodblite::document::ObjectId::generate(),
            user_id: user.id.clone(),
            name: token_name.to_string(),
            token_hash: digest,
            prefix,
            created_at: now_rfc3339(),
            last_used_at: None,
            expires_at: None,
        };
        self.tokens.insert(&token)?;
        Ok((token, plain))
    }

    /// 列出用户的全部 Token。
    pub fn list_tokens(&self, user: &User) -> Result<Vec<ApiToken>, AppError> {
        self.tokens.list_for_user(&user.id)
    }

    /// 删除用户的指定 Token。
    pub fn delete_token(&self, user: &User, token_id: &str) -> Result<(), AppError> {
        let removed = self.tokens.delete_for_user(token_id, &user.id)?;
        if !removed {
            return Err(AppError::NotFound("Token 不存在".to_string()));
        }
        Ok(())
    }

    /// 更新当前用户头像。
    pub fn update_avatar(&self, user: &User, update: AvatarUpdate) -> Result<UserView, AppError> {
        let (avatar, upload) = update.validate()?;

        match upload {
            Some(upload) => {
                let image = AvatarImage {
                    id: user.id.clone(),
                    mime: upload.mime,
                    data: upload.data,
                    updated_at: now_rfc3339(),
                };
                self.avatars.upsert(&image)?;
            }
            None => {
                // 切回默认或生成头像时清理旧的上传图片。
                self.avatars.delete_for_user(&user.id)?;
            }
        }

        let update = Update::from_value(&json!({ "$set": { "avatar": avatar } }))
            .map_err(|error| AppError::Internal(format!("头像更新解析失败: {error}")))?;
        self.users.update_by_id(&user.id, &update)?;

        self.users
            .find_by_id(&user.id)?
            .map(|user| user.view())
            .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))
    }

    /// 列出当前用户绑定的提交邮箱。
    pub fn list_emails(&self, user: &User) -> Result<Vec<UserEmailView>, AppError> {
        Ok(self
            .emails
            .list_for_user(&user.id)?
            .into_iter()
            .map(|item| item.view())
            .collect())
    }

    /// 新增提交邮箱，首个邮箱自动成为主邮箱。
    pub fn add_email(&self, user: &User, raw: &str) -> Result<UserEmailView, AppError> {
        let email = normalize_email(raw);
        if !is_valid_email(&email) {
            return Err(AppError::BadRequest("邮箱格式不正确".to_string()));
        }
        if self.emails.find_by_email(&email)?.is_some() {
            return Err(AppError::Conflict(format!("邮箱 {email} 已被占用")));
        }

        let count = self.emails.count_for_user(&user.id)?;
        if count >= MAX_EMAILS_PER_USER {
            return Err(AppError::BadRequest(format!(
                "最多绑定 {MAX_EMAILS_PER_USER} 个邮箱"
            )));
        }

        // 首个邮箱补为主邮箱，并同步对外展示的 users.email。
        let is_primary = count == 0;
        let binding = UserEmail {
            id: nodblite::document::ObjectId::generate(),
            user_id: user.id.clone(),
            email: email.clone(),
            is_primary,
            created_at: now_rfc3339(),
        };
        self.emails.insert(&binding)?;

        if is_primary {
            self.sync_primary_email(&user.id, &email)?;
        }

        Ok(binding.view())
    }

    /// 删除非主邮箱。
    pub fn delete_email(&self, user: &User, id: &str) -> Result<(), AppError> {
        let target = self
            .emails
            .list_for_user(&user.id)?
            .into_iter()
            .find(|item| item.id == id)
            .ok_or_else(|| AppError::NotFound("邮箱不存在".to_string()))?;

        if target.is_primary {
            return Err(AppError::BadRequest(
                "请先将其他邮箱设为主邮箱".to_string(),
            ));
        }

        self.emails.delete_for_user(id, &user.id)?;
        Ok(())
    }

    /// 设置主邮箱，并同步 users.email。
    pub fn set_primary_email(&self, user: &User, id: &str) -> Result<UserView, AppError> {
        let emails = self.emails.list_for_user(&user.id)?;
        let target = emails
            .iter()
            .find(|item| item.id == id)
            .ok_or_else(|| AppError::NotFound("邮箱不存在".to_string()))?;

        for item in &emails {
            if item.is_primary && item.id != target.id {
                self.emails.update_primary(&item.id, false)?;
            }
        }
        self.emails.update_primary(&target.id, true)?;
        self.sync_primary_email(&user.id, &target.email)?;

        self.users
            .find_by_id(&user.id)?
            .map(|user| user.view())
            .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))
    }

    /// 把主邮箱写入用户文档，供现有展示与检索复用。
    fn sync_primary_email(&self, user_id: &str, email: &str) -> Result<(), AppError> {
        let update = Update::from_value(&json!({ "$set": { "email": email } }))
            .map_err(|error| AppError::Internal(format!("邮箱更新解析失败: {error}")))?;
        self.users.update_by_id(user_id, &update)?;
        Ok(())
    }

    /// 按用户名读取上传头像图片。
    pub fn avatar_image(&self, username: &str) -> Result<Option<AvatarImage>, AppError> {
        let normalized = username.trim().to_ascii_lowercase();
        let user = match self.users.find_by_username(&normalized)? {
            Some(user) => user,
            None => return Ok(None),
        };

        self.avatars.find_by_user(&user.id)
    }

    /// 把推送新增提交中的作者邮箱绑定到推送者。
    ///
    /// 已被其他账号绑定的邮箱跳过，写入冲突也只告警，不影响推送结果。
    /// 返回本次新绑定的数量。
    pub fn bind_push_emails(
        &self,
        user: &User,
        emails: &[String],
        limit: usize,
    ) -> Result<usize, AppError> {
        let mut bound = 0;
        for raw in emails {
            if bound >= limit {
                break;
            }

            let email = normalize_email(raw);
            if email.is_empty() || self.emails.find_by_email(&email)?.is_some() {
                continue;
            }

            let binding = UserEmail {
                id: nodblite::document::ObjectId::generate(),
                user_id: user.id.clone(),
                email,
                is_primary: false,
                created_at: now_rfc3339(),
            };
            match self.emails.insert(&binding) {
                Ok(()) => bound += 1,
                Err(error) => tracing::warn!(%error, user = %user.username, "推送邮箱自动绑定失败"),
            }
        }

        Ok(bound)
    }

    /// 更新当前用户的界面主题偏好。
    pub fn update_theme(&self, user: &User, theme: Theme) -> Result<UserView, AppError> {
        let update = Update::from_value(&json!({ "$set": { "theme": theme } }))
            .map_err(|error| AppError::Internal(format!("主题更新解析失败: {error}")))?;
        self.users.update_by_id(&user.id, &update)?;

        self.users
            .find_by_id(&user.id)?
            .map(|user| user.view())
            .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))
    }

    /// 列出用户的 SSH 公钥。
    pub fn list_ssh_keys(&self, user: &User) -> Result<Vec<SshKeyView>, AppError> {
        Ok(self
            .ssh_keys
            .list_for_user(&user.id)?
            .into_iter()
            .map(|key| key.view())
            .collect())
    }

    /// 新增 SSH 公钥。
    pub fn add_ssh_key(
        &self,
        user: &User,
        name: &str,
        public_key: &str,
    ) -> Result<SshKeyView, AppError> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 64 {
            return Err(AppError::BadRequest(
                "公钥名称长度必须在 1 到 64 个字符之间".to_string(),
            ));
        }

        let raw = public_key.trim();
        if raw.is_empty() || raw.len() > 16 * 1024 {
            return Err(AppError::BadRequest("公钥内容不合法".to_string()));
        }

        let parsed = PublicKey::from_openssh(raw)
            .map_err(|_| AppError::BadRequest("公钥格式不正确".to_string()))?;
        let canonical = parsed
            .to_openssh()
            .map_err(|_| AppError::BadRequest("公钥格式不正确".to_string()))?;
        let fingerprint = parsed.fingerprint(HashAlg::Sha256).to_string();

        if self.ssh_keys.exists_by_fingerprint(&fingerprint)? {
            return Err(AppError::Conflict("该 SSH 公钥已存在".to_string()));
        }

        let key = SshKey {
            id: nodblite::document::ObjectId::generate(),
            user_id: user.id.clone(),
            name: name.to_string(),
            public_key: canonical,
            fingerprint,
            key_type: parsed.algorithm().as_str().to_string(),
            created_at: now_rfc3339(),
            last_used_at: None,
        };
        self.ssh_keys.insert(&key)?;
        Ok(key.view())
    }

    /// 判断指纹是否已登记，用于 SSH 公钥探测阶段。
    pub fn ssh_key_exists(&self, fingerprint: &str) -> Result<bool, AppError> {
        self.ssh_keys.exists_by_fingerprint(fingerprint)
    }

    /// 删除用户的 SSH 公钥。
    pub fn delete_ssh_key(&self, user: &User, key_id: &str) -> Result<(), AppError> {
        let removed = self.ssh_keys.delete_for_user(key_id, &user.id)?;
        if !removed {
            return Err(AppError::NotFound("SSH 公钥不存在".to_string()));
        }
        Ok(())
    }

    /// 按 SHA256 指纹认证 SSH 用户。
    ///
    /// 禁用账号会立即失效；成功认证后记录最近使用时间。
    pub fn authenticate_ssh_key(&self, fingerprint: &str) -> Result<Option<User>, AppError> {
        let Some(key) = self.ssh_keys.find_by_fingerprint(fingerprint)? else {
            return Ok(None);
        };
        let Some(user) = self.users.find_by_id(&key.user_id)? else {
            return Ok(None);
        };
        if user.is_disabled {
            return Ok(None);
        }

        if let Err(error) = self.ssh_keys.touch_last_used(&key.id, &now_rfc3339()) {
            tracing::warn!(error = %error, "更新 SSH 公钥使用时间失败");
        }
        Ok(Some(user))
    }

    /// 使用用户名与「口令或 Token」进行认证，供 Git HTTP Basic 使用。
    ///
    /// 优先按 Token 校验；失败后再按口令校验。
    pub fn authenticate_secret(
        &self,
        username: &str,
        secret: &str,
    ) -> Result<Option<User>, AppError> {
        let normalized = username.trim().to_ascii_lowercase();
        let user = match self.users.find_by_username(&normalized)? {
            Some(user) => user,
            None => return Ok(None),
        };

        if user.is_disabled {
            return Ok(None);
        }

        if self.authenticate_token_for_user(&user, secret)? {
            return Ok(Some(user));
        }

        if PasswordCrypto::verify(secret, &user.password_hash) {
            return Ok(Some(user));
        }

        Ok(None)
    }

    /// 使用 Token 明文认证，供 Bearer 方式使用。
    pub fn authenticate_token(&self, plain: &str) -> Result<Option<User>, AppError> {
        let digest = TokenCrypto::sha256_hex(plain.as_bytes());
        let token = match self.tokens.find_by_hash(&digest)? {
            Some(token) => token,
            None => return Ok(None),
        };

        if token.expires_at.as_deref().map(is_expired).unwrap_or(false) {
            return Ok(None);
        }

        let user = match self.users.find_by_id(&token.user_id)? {
            Some(user) => user,
            None => return Ok(None),
        };

        if user.is_disabled {
            return Ok(None);
        }

        self.tokens.touch(&token.id, &now_rfc3339())?;
        Ok(Some(user))
    }

    /// 校验某个用户的 Token 明文是否匹配。
    fn authenticate_token_for_user(&self, user: &User, plain: &str) -> Result<bool, AppError> {
        if !plain.starts_with(crate::security::TOKEN_PREFIX) {
            return Ok(false);
        }

        let digest = TokenCrypto::sha256_hex(plain.as_bytes());
        let token = match self.tokens.find_by_hash(&digest)? {
            Some(token) => token,
            None => return Ok(false),
        };

        if token.user_id != user.id {
            return Ok(false);
        }

        if token.expires_at.as_deref().map(is_expired).unwrap_or(false) {
            return Ok(false);
        }

        self.tokens.touch(&token.id, &now_rfc3339())?;
        Ok(true)
    }

    /// 创建会话并返回会话 ID。
    fn create_session(&self, user_id: &str) -> Result<String, AppError> {
        let session = Session {
            id: TokenCrypto::random_id(32)?,
            user_id: user_id.to_string(),
            created_at: now_rfc3339(),
            expires_at: now_plus_days_rfc3339(self.config.session_days),
        };
        self.sessions.insert(&session)?;
        Ok(session.id)
    }

    /// 校验并规范化用户名。
    pub fn validate_username(raw: &str) -> Result<String, AppError> {
        let name = raw.trim().to_ascii_lowercase();
        let length = name.chars().count();

        if !(3..=32).contains(&length) {
            return Err(AppError::BadRequest(
                "用户名长度必须在 3 到 32 个字符之间".to_string(),
            ));
        }

        let valid = name.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '-'
                || character == '_'
        });
        if !valid {
            return Err(AppError::BadRequest(
                "用户名只能包含小写字母、数字、连字符与下划线".to_string(),
            ));
        }

        Ok(name)
    }

    /// 校验口令强度。
    pub fn validate_password(password: &str) -> Result<(), AppError> {
        if password.chars().count() < 8 {
            return Err(AppError::BadRequest("口令至少需要 8 个字符".to_string()));
        }
        if password.chars().count() > 128 {
            return Err(AppError::BadRequest("口令不能超过 128 个字符".to_string()));
        }
        Ok(())
    }
}
