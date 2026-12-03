//! 基于 gix 的只读仓库浏览。
//!
//! 该模块只读取裸仓库对象，不修改引用，因此不需要额外加锁。
//! 所有方法在同步上下文中执行，调用方应放入 `spawn_blocking`。

use std::path::Path;

use gix::bstr::BStr;
use serde::{Deserialize, Serialize};

use crate::{error::AppError, util::timestamp_to_rfc3339};

/// 单个分支信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchInfo {
    /// 分支名，不含 `refs/heads/`。
    pub name: String,
    /// 分支指向的提交 ID。
    pub target: String,
    /// 是否为默认分支。
    pub is_default: bool,
    /// 分支最新提交时间，RFC3339。
    pub committed_at: String,
}

/// 单条提交信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitInfo {
    /// 完整提交 ID。
    pub id: String,
    /// 短提交 ID。
    pub short_id: String,
    /// 提交标题与正文。
    pub message: String,
    /// 作者名。
    pub author_name: String,
    /// 作者邮箱。
    pub author_email: String,
    /// 提交时间，RFC3339。
    pub committed_at: String,
    /// 父提交 ID 列表。
    pub parents: Vec<String>,
}

/// 目录项类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TreeEntryKind {
    /// 目录。
    Tree,
    /// 文件。
    Blob,
}

/// 目录项信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeEntryInfo {
    /// 文件名。
    pub name: String,
    /// 相对仓库根的路径。
    pub path: String,
    /// 类型。
    pub kind: TreeEntryKind,
    /// 文件大小，目录为 `None`。
    pub size: Option<usize>,
    /// Git 模式字符串。
    pub mode: String,
}

/// 目录列表响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeResponse {
    /// 当前目录路径。
    pub path: String,
    /// 目录项列表。
    pub entries: Vec<TreeEntryInfo>,
}

/// 文件内容响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlobInfo {
    /// 文件路径。
    pub path: String,
    /// 文件名。
    pub name: String,
    /// 文本内容；二进制文件为空字符串。
    pub content: String,
    /// 文件大小。
    pub size: usize,
    /// 是否为二进制文件。
    pub is_binary: bool,
    /// 内容是否因体积被截断。
    pub truncated: bool,
}

/// 单文件最大读取字节数，超出部分截断。
const MAX_BLOB_BYTES: usize = 512 * 1024;

/// 仓库浏览服务。
pub struct GitBrowser;

impl GitBrowser {
    /// 列出全部分支。
    pub fn branches(repo_path: &Path) -> Result<Vec<BranchInfo>, AppError> {
        let repository = Self::open(repo_path)?;
        let default_branch = Self::default_branch(&repository);
        let mut branches = Vec::new();

        if let Ok(platform) = repository.references()
            && let Ok(references) = platform.all()
        {
            for reference in references.flatten() {
                let full_name = reference.name().as_bstr().to_string();
                let Some(name) = full_name.strip_prefix("refs/heads/") else {
                    continue;
                };
                let Some(id) = reference.try_id() else {
                    continue;
                };
                let object_id = id.detach();
                let committed_at = repository
                    .find_commit(object_id)
                    .ok()
                    .and_then(|commit| commit.time().ok())
                    .map(|time| timestamp_to_rfc3339(time.seconds as i64))
                    .unwrap_or_default();
                branches.push(BranchInfo {
                    name: name.to_string(),
                    target: object_id.to_string(),
                    is_default: name == default_branch,
                    committed_at,
                });
            }
        }

        branches.sort_by(|left, right| left.name.cmp(&right.name));
        Ok(branches)
    }

    /// 列出提交历史。
    pub fn commits(
        repo_path: &Path,
        revision: Option<&str>,
        skip: usize,
        limit: usize,
    ) -> Result<Vec<CommitInfo>, AppError> {
        let repository = Self::open(repo_path)?;
        let Some(commit) = Self::resolve_commit(&repository, revision)? else {
            return Ok(Vec::new());
        };

        let walk = repository
            .rev_walk([commit.id])
            .all()
            .map_err(|error| AppError::Internal(format!("提交遍历失败: {error}")))?;

        let mut commits = Vec::new();
        for info in walk.skip(skip).take(limit) {
            let info =
                info.map_err(|error| AppError::Internal(format!("提交读取失败: {error}")))?;
            let commit = info
                .object()
                .map_err(|error| AppError::Internal(format!("提交对象读取失败: {error}")))?;
            let author = commit
                .author()
                .map_err(|error| AppError::Internal(format!("作者信息解析失败: {error}")))?;
            let time = commit
                .time()
                .map_err(|error| AppError::Internal(format!("提交时间解析失败: {error}")))?;
            let message = commit
                .message_raw()
                .map(|message| message.to_string())
                .unwrap_or_default();

            commits.push(CommitInfo {
                id: commit.id.to_string(),
                short_id: commit.id.to_string().chars().take(8).collect(),
                message: message.trim().to_string(),
                author_name: author.name.to_string(),
                author_email: author.email.to_string(),
                committed_at: timestamp_to_rfc3339(time.seconds as i64),
                parents: commit
                    .parent_ids()
                    .map(|id| id.detach().to_string())
                    .collect(),
            });
        }

        Ok(commits)
    }

    /// 列出指定目录。
    pub fn tree(
        repo_path: &Path,
        revision: Option<&str>,
        directory: &str,
    ) -> Result<TreeResponse, AppError> {
        let repository = Self::open(repo_path)?;
        let Some(commit) = Self::resolve_commit(&repository, revision)? else {
            return Ok(TreeResponse {
                path: directory.to_string(),
                entries: Vec::new(),
            });
        };

        let root = commit
            .tree()
            .map_err(|error| AppError::Internal(format!("根目录读取失败: {error}")))?;
        let tree = Self::lookup_tree(&root, directory)?;

        let mut entries = Vec::new();
        for entry in tree.iter().flatten() {
            let name = entry.filename().to_string();
            let path = match directory.is_empty() {
                true => name.clone(),
                false => format!("{directory}/{name}"),
            };
            let kind = match entry.mode().is_tree() {
                true => TreeEntryKind::Tree,
                false => TreeEntryKind::Blob,
            };
            let size = match kind {
                TreeEntryKind::Tree => None,
                TreeEntryKind::Blob => entry.object().ok().map(|object| object.data.len()),
            };

            entries.push(TreeEntryInfo {
                name,
                path,
                kind,
                size,
                mode: entry.mode().kind().as_octal_str().to_string(),
            });
        }

        entries.sort_by(|left, right| match (left.kind, right.kind) {
            (TreeEntryKind::Tree, TreeEntryKind::Blob) => std::cmp::Ordering::Less,
            (TreeEntryKind::Blob, TreeEntryKind::Tree) => std::cmp::Ordering::Greater,
            _ => left.name.to_lowercase().cmp(&right.name.to_lowercase()),
        });

        Ok(TreeResponse {
            path: directory.to_string(),
            entries,
        })
    }

    /// 读取文件内容。
    pub fn blob(
        repo_path: &Path,
        revision: Option<&str>,
        file_path: &str,
    ) -> Result<BlobInfo, AppError> {
        let repository = Self::open(repo_path)?;
        let Some(commit) = Self::resolve_commit(&repository, revision)? else {
            return Err(AppError::NotFound("仓库暂无提交".to_string()));
        };

        let root = commit
            .tree()
            .map_err(|error| AppError::Internal(format!("根目录读取失败: {error}")))?;
        let entry = Self::lookup_entry(&root, file_path)?
            .ok_or_else(|| AppError::NotFound(format!("文件 {file_path} 不存在")))?;

        if entry.mode().is_tree() {
            return Err(AppError::BadRequest(format!("{file_path} 是目录")));
        }

        let blob = entry
            .object()
            .map_err(|error| AppError::Internal(format!("文件对象读取失败: {error}")))?
            .into_blob();
        let size = blob.data.len();
        let is_binary = blob.data.contains(&0);
        let truncated = !is_binary && size > MAX_BLOB_BYTES;
        let bytes = match truncated {
            true => &blob.data[..MAX_BLOB_BYTES],
            false => &blob.data[..],
        };
        let content = match is_binary {
            true => String::new(),
            false => String::from_utf8_lossy(bytes).to_string(),
        };

        Ok(BlobInfo {
            path: file_path.to_string(),
            name: Path::new(file_path)
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| file_path.to_string()),
            content,
            size,
            is_binary,
            truncated,
        })
    }

    /// 读取仓库根目录的 README。
    pub fn readme(repo_path: &Path, revision: Option<&str>) -> Result<Option<BlobInfo>, AppError> {
        let repository = Self::open(repo_path)?;
        let Some(commit) = Self::resolve_commit(&repository, revision)? else {
            return Ok(None);
        };

        let root = commit
            .tree()
            .map_err(|error| AppError::Internal(format!("根目录读取失败: {error}")))?;

        let mut candidates: Vec<String> = root
            .iter()
            .flatten()
            .filter(|entry| entry.mode().is_blob())
            .map(|entry| entry.filename().to_string())
            .filter(|name| {
                let lower = name.to_lowercase();
                lower.starts_with("readme")
                    && (lower.ends_with(".md")
                        || lower.ends_with(".markdown")
                        || lower.ends_with(".txt")
                        || lower == "readme")
            })
            .collect();

        candidates.sort_by_key(|name| match name.to_lowercase().as_str() {
            "readme.md" => 0,
            "readme.markdown" => 1,
            _ => 2,
        });

        match candidates.first() {
            Some(name) => Self::blob(repo_path, revision, name).map(Some),
            None => Ok(None),
        }
    }

    /// 打开裸仓库。
    fn open(repo_path: &Path) -> Result<gix::Repository, AppError> {
        gix::open(repo_path).map_err(|error| AppError::Internal(format!("打开仓库失败: {error}")))
    }

    /// 解析版本号；未指定时使用 HEAD。
    fn resolve_commit<'repo>(
        repository: &'repo gix::Repository,
        revision: Option<&str>,
    ) -> Result<Option<gix::Commit<'repo>>, AppError> {
        let id = match revision {
            Some(revision) if !revision.is_empty() => repository
                .rev_parse_single(BStr::new(revision))
                .ok()
                .map(|id| id.detach()),
            _ => repository.head_id().ok().map(|id| id.detach()),
        };

        match id {
            Some(id) => repository
                .find_commit(id)
                .map(Some)
                .map_err(|error| AppError::Internal(format!("提交查找失败: {error}"))),
            None => Ok(None),
        }
    }

    /// 在根树中查找目录。
    fn lookup_tree<'repo>(
        root: &gix::Tree<'repo>,
        directory: &str,
    ) -> Result<gix::Tree<'repo>, AppError> {
        if directory.is_empty() {
            return Ok(root.clone());
        }

        let entry = Self::lookup_entry(root, directory)?
            .ok_or_else(|| AppError::NotFound(format!("目录 {directory} 不存在")))?;

        if !entry.mode().is_tree() {
            return Err(AppError::BadRequest(format!("{directory} 不是目录")));
        }

        Ok(entry
            .object()
            .map_err(|error| AppError::Internal(format!("目录对象读取失败: {error}")))?
            .into_tree())
    }

    /// 在根树中查找路径对应的条目。
    fn lookup_entry<'repo>(
        root: &gix::Tree<'repo>,
        path: &str,
    ) -> Result<Option<gix::object::tree::Entry<'repo>>, AppError> {
        if path
            .split('/')
            .any(|component| component == ".." || component.is_empty())
        {
            return Err(AppError::BadRequest("非法路径".to_string()));
        }

        let components: Vec<&str> = path.split('/').collect();
        let mut tree = root.clone();

        for (index, component) in components.iter().enumerate() {
            let entry = match tree.find_entry(*component) {
                Some(entry) => entry.to_owned(),
                None => return Ok(None),
            };

            if index + 1 == components.len() {
                return Ok(Some(entry));
            }

            if !entry.mode().is_tree() {
                return Err(AppError::BadRequest(format!("{path} 不是合法路径")));
            }

            tree = entry
                .object()
                .map_err(|error| AppError::Internal(format!("目录对象读取失败: {error}")))?
                .into_tree();
        }

        Ok(None)
    }

    /// 获取默认分支。
    fn default_branch(repository: &gix::Repository) -> String {
        repository
            .head_name()
            .ok()
            .flatten()
            .map(|name| name.shorten().to_string())
            .unwrap_or_else(|| "main".to_string())
    }
}
