//! 仓库服务。
//!
//! 负责仓库元数据、裸仓库目录与 gitserver 动态注册表三者的一致性。
//! 所有会改变仓库生命周期的操作都按「先落盘、再写库、最后注册」或
//! 相反的补偿顺序执行，避免出现半成品状态。

use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use gitserver_core::discovery::RepoInfo;
use gitserver_http::SharedState;
use nodblite::query::Update;
use serde_json::json;

use crate::{
    error::AppError,
    models::{Repository, User, Visibility},
    store::RepositoryStore,
    util::now_rfc3339,
};

/// 创建仓库的输入参数。
#[derive(Debug, Clone)]
pub struct CreateRepoInput {
    /// 仓库名，可带 `.git` 后缀。
    pub name: String,
    /// 仓库描述。
    pub description: String,
    /// 可见性。
    pub visibility: Visibility,
}

/// 更新仓库的输入参数。
#[derive(Debug, Clone)]
pub struct UpdateRepoInput {
    /// 新的仓库描述。
    pub description: String,
    /// 新的可见性。
    pub visibility: Visibility,
}

/// 仓库服务。
pub struct RepoService {
    /// 仓库数据访问。
    store: Arc<RepositoryStore>,
    /// 裸仓库根目录。
    git_root: PathBuf,
    /// gitserver 共享状态，用于动态注册仓库。
    git_state: SharedState,
}

impl RepoService {
    /// 创建仓库服务。
    pub fn new(store: Arc<RepositoryStore>, git_root: PathBuf, git_state: SharedState) -> Self {
        Self {
            store,
            git_root,
            git_state,
        }
    }

    /// 启动时把数据库中的仓库同步到 gitserver 动态注册表。
    pub fn sync_registry(&self) -> Result<(), AppError> {
        for repository in self.store.list_all()? {
            let path = self.repo_path(&repository);
            if !path.exists() {
                tracing::warn!(
                    owner = %repository.owner,
                    name = %repository.name,
                    path = %path.display(),
                    "仓库目录缺失，跳过注册"
                );
                continue;
            }

            let info = self.repo_info(&repository, path);
            if let Err(error) = self.git_state.register_repo(info) {
                tracing::warn!(error = %error, "仓库注册失败");
            }
        }
        Ok(())
    }

    /// 创建仓库。
    pub fn create(&self, owner: &User, input: CreateRepoInput) -> Result<Repository, AppError> {
        let name = Self::normalize_repo_name(&input.name)?;
        let description = Self::normalize_description(&input.description);

        if self
            .store
            .find_by_owner_and_name(&owner.username, &name)?
            .is_some()
        {
            return Err(AppError::Conflict(format!("仓库 {name} 已存在")));
        }

        let repository = Repository {
            id: nodblite::document::ObjectId::generate(),
            owner: owner.username.clone(),
            name: name.clone(),
            description,
            visibility: input.visibility,
            default_branch: "main".to_string(),
            created_at: now_rfc3339(),
            updated_at: now_rfc3339(),
            pushed_at: None,
        };

        let path = self.repo_path(&repository);
        if path.exists() {
            return Err(AppError::Conflict(format!(
                "仓库目录已存在: {}",
                path.display()
            )));
        }

        self.initialize_bare_repository(&path, &repository.default_branch)?;

        if let Err(error) = self.store.insert(&repository) {
            // 数据库写入失败时回滚已创建的目录。
            let _ = fs::remove_dir_all(&path);
            return Err(error);
        }

        let info = self.repo_info(&repository, path.clone());
        if let Err(error) = self.git_state.register_repo(info) {
            // 注册失败时回滚数据库与目录，保持三者一致。
            let _ = self.store.delete(&repository.id);
            let _ = fs::remove_dir_all(&path);
            return Err(AppError::Internal(format!("仓库注册失败: {error}")));
        }

        Ok(repository)
    }

    /// 删除仓库。
    pub fn delete(&self, repository: &Repository) -> Result<(), AppError> {
        let relative = self.relative_repo_path(repository);
        let _ = self.git_state.unregister_repo(&relative);

        let path = self.repo_path(repository);
        if path.exists() {
            fs::remove_dir_all(&path)?;
        }

        self.store.delete(&repository.id)?;
        Ok(())
    }

    /// 更新仓库描述与可见性。
    pub fn update(
        &self,
        repository: &Repository,
        input: UpdateRepoInput,
    ) -> Result<Repository, AppError> {
        let description = Self::normalize_description(&input.description);
        let now = now_rfc3339();
        let update = Update::from_value(&json!({
            "$set": {
                "description": description,
                "visibility": input.visibility,
                "updated_at": now
            }
        }))
        .map_err(|error| AppError::Internal(format!("仓库更新解析失败: {error}")))?;

        self.store.update_by_id(&repository.id, &update)?;
        self.find(&repository.owner, &repository.name)
    }

    /// 按所有者与仓库名查询。
    pub fn find(&self, owner: &str, name: &str) -> Result<Repository, AppError> {
        self.store
            .find_by_owner_and_name(owner, name)?
            .ok_or_else(|| AppError::NotFound(format!("仓库 {owner}/{name} 不存在")))
    }

    /// 查询当前用户可见的仓库列表。
    pub fn list_visible(&self, user: Option<&User>) -> Result<Vec<Repository>, AppError> {
        self.store
            .list_visible(user.map(|user| user.username.as_str()))
    }

    /// 查询可读仓库；不可读时按不存在处理，避免泄漏私有仓库信息。
    pub fn find_readable(
        &self,
        owner: &str,
        name: &str,
        user: Option<&User>,
    ) -> Result<Repository, AppError> {
        let repository = self.find(owner, name)?;
        if self.can_read(&repository, user) {
            return Ok(repository);
        }
        Err(AppError::NotFound(format!("仓库 {owner}/{name} 不存在")))
    }

    /// 查询可写仓库。
    pub fn find_writable(
        &self,
        owner: &str,
        name: &str,
        user: &User,
    ) -> Result<Repository, AppError> {
        let repository = self.find(owner, name)?;
        if self.can_write(&repository, user) {
            return Ok(repository);
        }
        Err(AppError::Forbidden)
    }

    /// 判断用户是否可读仓库。
    pub fn can_read(&self, repository: &Repository, user: Option<&User>) -> bool {
        match repository.visibility {
            Visibility::Public => true,
            Visibility::Private => user
                .map(|user| self.is_owner_or_admin(repository, user))
                .unwrap_or(false),
        }
    }

    /// 判断用户是否可写仓库。
    pub fn can_write(&self, repository: &Repository, user: &User) -> bool {
        self.is_owner_or_admin(repository, user)
    }

    /// 记录一次成功推送。
    pub fn mark_pushed(&self, repository: &Repository) -> Result<(), AppError> {
        let now = now_rfc3339();
        let update = Update::from_value(&json!({
            "$set": {
                "pushed_at": now,
                "updated_at": now
            }
        }))
        .map_err(|error| AppError::Internal(format!("仓库更新解析失败: {error}")))?;
        self.store.update_by_id(&repository.id, &update)
    }

    /// 返回仓库的裸仓库目录。
    pub fn repo_path(&self, repository: &Repository) -> PathBuf {
        self.git_root
            .join(&repository.owner)
            .join(format!("{}.git", repository.name))
    }

    /// 返回 gitserver 使用的相对路径。
    pub fn relative_repo_path(&self, repository: &Repository) -> String {
        format!("{}/{}.git", repository.owner, repository.name)
    }

    /// 校验并规范化仓库名。
    pub fn normalize_repo_name(raw: &str) -> Result<String, AppError> {
        let trimmed = raw.trim().to_ascii_lowercase();
        let name = trimmed.strip_suffix(".git").unwrap_or(&trimmed);
        let length = name.chars().count();

        if !(1..=64).contains(&length) {
            return Err(AppError::BadRequest(
                "仓库名长度必须在 1 到 64 个字符之间".to_string(),
            ));
        }

        let valid = name.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '-'
                || character == '_'
                || character == '.'
        });
        if !valid {
            return Err(AppError::BadRequest(
                "仓库名只能包含小写字母、数字、连字符、下划线与点".to_string(),
            ));
        }

        if name.starts_with('.') || name.contains("..") {
            return Err(AppError::BadRequest(
                "仓库名不能以点开头或包含连续点".to_string(),
            ));
        }

        Ok(name.to_string())
    }

    /// 初始化裸仓库并设置默认分支。
    fn initialize_bare_repository(
        &self,
        path: &Path,
        default_branch: &str,
    ) -> Result<(), AppError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        gix::init_bare(path)
            .map_err(|error| AppError::Internal(format!("初始化裸仓库失败: {error}")))?;

        // gix 默认使用 master，这里显式覆盖 HEAD 指向配置的默认分支。
        fs::write(
            path.join("HEAD"),
            format!("ref: refs/heads/{default_branch}\n"),
        )?;
        Ok(())
    }

    /// 构造 gitserver 的仓库描述。
    fn repo_info(&self, repository: &Repository, absolute_path: PathBuf) -> RepoInfo {
        RepoInfo {
            name: format!("{}.git", repository.name),
            relative_path: self.relative_repo_path(repository),
            absolute_path,
            description: Some(repository.description.clone()),
        }
    }

    /// 判断是否为所有者或管理员。
    fn is_owner_or_admin(&self, repository: &Repository, user: &User) -> bool {
        user.is_admin || repository.owner == user.username
    }

    /// 规范化描述长度。
    fn normalize_description(raw: &str) -> String {
        raw.trim().chars().take(512).collect()
    }
}
