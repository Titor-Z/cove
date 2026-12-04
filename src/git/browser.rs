//! 基于 gix 的只读仓库浏览。
//!
//! 该模块只读取裸仓库对象，不修改引用，因此不需要额外加锁。
//! 所有方法在同步上下文中执行，调用方应放入 `spawn_blocking`。

use std::collections::{HashMap, HashSet};
use std::path::Path;

use gix::bstr::{BStr, ByteSlice};
use gix::object::tree::diff::Change;
use serde::{Deserialize, Serialize};

use crate::{error::AppError, git::cache, util::timestamp_to_rfc3339};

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
    /// 最后修改该条目的提交，目录或未知时为 `None`。
    #[serde(default)]
    pub last_commit: Option<CommitSummary>,
}

/// 目录项的最后提交摘要。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitSummary {
    /// 短提交 ID。
    pub short_id: String,
    /// 提交标题。
    pub title: String,
    /// 作者名。
    pub author_name: String,
    /// 提交时间，RFC3339。
    pub committed_at: String,
}

/// 目录列表响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeResponse {
    /// 当前目录路径。
    pub path: String,
    /// 目录项列表。
    pub entries: Vec<TreeEntryInfo>,
}

/// 标签信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagInfo {
    /// 标签名，不含 `refs/tags/`。
    pub name: String,
    /// 标签剥离后指向的提交 ID。
    pub target: String,
    /// 是否为附注标签。
    pub annotated: bool,
    /// 目标提交标题。
    pub subject: String,
    /// 目标提交作者名。
    pub author: String,
    /// 目标提交时间，RFC3339。
    pub committed_at: String,
}

/// 文件搜索结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMatch {
    /// 文件名。
    pub name: String,
    /// 相对仓库根的路径。
    pub path: String,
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

/// 贡献者信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContributorInfo {
    /// 作者名。
    pub name: String,
    /// 作者邮箱，用于头像与去重。
    pub email: String,
    /// 提交数。
    pub commits: usize,
}

/// 语言占比信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageInfo {
    /// 语言名。
    pub name: String,
    /// 该语言文件总字节数。
    pub bytes: usize,
}

/// 单文件最大读取字节数，超出部分截断。
const MAX_BLOB_BYTES: usize = 512 * 1024;

/// 语言统计最多扫描的文件数，避免大仓库拖慢首页。
const MAX_LANGUAGE_FILES: usize = 3000;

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

    /// 列出全部标签。
    pub fn tags(repo_path: &Path) -> Result<Vec<TagInfo>, AppError> {
        let repository = Self::open(repo_path)?;
        let mut tags = Vec::new();

        if let Ok(platform) = repository.references()
            && let Ok(references) = platform.tags()
        {
            for reference in references.flatten() {
                let full_name = reference.name().as_bstr().to_string();
                let Some(name) = full_name.strip_prefix("refs/tags/") else {
                    continue;
                };
                let Some(id) = reference.try_id() else {
                    continue;
                };
                let Ok(object) = repository.find_object(id) else {
                    continue;
                };
                // 附注标签先剥离到提交，轻量标签本身即提交。
                let annotated = object.kind == gix::object::Kind::Tag;
                let Ok(commit) = object
                    .peel_to_kind(gix::object::Kind::Commit)
                    .map(|object| object.into_commit())
                else {
                    continue;
                };

                tags.push(TagInfo {
                    name: name.to_string(),
                    target: commit.id.to_string(),
                    annotated,
                    subject: commit
                        .message_raw()
                        .map(|message| message.to_string())
                        .unwrap_or_default()
                        .lines()
                        .next()
                        .unwrap_or_default()
                        .to_string(),
                    author: commit
                        .author()
                        .map(|author| author.name.to_string())
                        .unwrap_or_default(),
                    committed_at: commit
                        .time()
                        .map(|time| timestamp_to_rfc3339(time.seconds as i64))
                        .unwrap_or_default(),
                });
            }
        }

        tags.sort_by(|left, right| right.name.cmp(&left.name));
        Ok(tags)
    }

    /// 按路径关键字搜索文件，最多返回 `limit` 条。
    pub fn search_files(
        repo_path: &Path,
        revision: Option<&str>,
        query: &str,
        limit: usize,
    ) -> Result<Vec<FileMatch>, AppError> {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return Ok(Vec::new());
        }

        let repository = Self::open(repo_path)?;
        let Some(commit) = Self::resolve_commit(&repository, revision)? else {
            return Ok(Vec::new());
        };
        let tree = commit
            .tree()
            .map_err(|error| AppError::Internal(format!("根目录读取失败: {error}")))?;
        let entries = tree
            .traverse()
            .breadthfirst
            .files()
            .map_err(|error| AppError::Internal(format!("文件遍历失败: {error}")))?;

        let mut matches = Vec::new();
        for entry in entries {
            if !entry.mode.is_blob() {
                continue;
            }

            let path = entry.filepath.to_string();
            if !path.to_lowercase().contains(&needle) {
                continue;
            }

            let name = path.rsplit('/').next().unwrap_or(&path).to_string();
            matches.push(FileMatch { name, path });

            if matches.len() >= limit {
                break;
            }
        }

        Ok(matches)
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

    /// 按作者聚合提交历史，返回提交数最多的 `limit` 位贡献者。
    pub fn contributors(
        repo_path: &Path,
        revision: Option<&str>,
        limit: usize,
    ) -> Result<Vec<ContributorInfo>, AppError> {
        let repository = Self::open(repo_path)?;
        let Some(commit) = Self::resolve_commit(&repository, revision)? else {
            return Ok(Vec::new());
        };

        let walk = repository
            .rev_walk([commit.id])
            .all()
            .map_err(|error| AppError::Internal(format!("提交遍历失败: {error}")))?;

        let mut counts: HashMap<(String, String), usize> = HashMap::new();
        for info in walk {
            let info = info.map_err(|error| AppError::Internal(format!("提交读取失败: {error}")))?;
            let commit = info
                .object()
                .map_err(|error| AppError::Internal(format!("提交对象读取失败: {error}")))?;
            let author = commit
                .author()
                .map_err(|error| AppError::Internal(format!("作者信息解析失败: {error}")))?;

            let key = (author.name.to_string(), author.email.to_string());
            *counts.entry(key).or_insert(0) += 1;
        }

        let mut contributors: Vec<ContributorInfo> = counts
            .into_iter()
            .map(|((name, email), commits)| ContributorInfo {
                name,
                email,
                commits,
            })
            .collect();
        contributors.sort_by(|left, right| {
            right
                .commits
                .cmp(&left.commits)
                .then_with(|| left.name.cmp(&right.name))
        });
        contributors.truncate(limit);
        Ok(contributors)
    }

    /// 记录仓库当前全部引用的指向，用于推送后计算新增提交。
    pub fn references_snapshot(
        repo_path: &Path,
    ) -> Result<HashMap<String, gix::ObjectId>, AppError> {
        let repository = Self::open(repo_path)?;
        let platform = repository
            .references()
            .map_err(|error| AppError::Internal(format!("引用平台初始化失败: {error}")))?;
        let references = platform
            .all()
            .map_err(|error| AppError::Internal(format!("引用读取失败: {error}")))?;

        let mut snapshot = HashMap::new();
        for reference in references.flatten() {
            let Some(id) = reference.try_id() else {
                continue;
            };
            snapshot.insert(reference.name().as_bstr().to_string(), id.detach());
        }
        Ok(snapshot)
    }

    /// 计算相对推送前新增提交的作者邮箱，小写去重，最多 `limit` 个。
    pub fn added_author_emails(
        repo_path: &Path,
        before: &HashMap<String, gix::ObjectId>,
        limit: usize,
    ) -> Result<Vec<String>, AppError> {
        let repository = Self::open(repo_path)?;
        let platform = repository
            .references()
            .map_err(|error| AppError::Internal(format!("引用平台初始化失败: {error}")))?;
        let references = platform
            .all()
            .map_err(|error| AppError::Internal(format!("引用读取失败: {error}")))?;
        let hidden: Vec<gix::ObjectId> = before.values().copied().collect();

        let mut emails: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        for reference in references.flatten() {
            let Some(id) = reference.try_id() else {
                continue;
            };
            let new_tip = id.detach();
            if before.values().any(|old| *old == new_tip) {
                continue;
            }

            let walk = repository
                .rev_walk([new_tip])
                .with_hidden(hidden.iter().copied())
                .all()
                .map_err(|error| AppError::Internal(format!("提交遍历失败: {error}")))?;
            for info in walk {
                let info =
                    info.map_err(|error| AppError::Internal(format!("提交读取失败: {error}")))?;
                let commit = info
                    .object()
                    .map_err(|error| AppError::Internal(format!("提交对象读取失败: {error}")))?;
                let author = commit
                    .author()
                    .map_err(|error| AppError::Internal(format!("作者信息解析失败: {error}")))?;
                let email = crate::util::normalize_email(&author.email.to_string());
                if email.is_empty() || !seen.insert(email.clone()) {
                    continue;
                }

                emails.push(email);
                if emails.len() >= limit {
                    return Ok(emails);
                }
            }
        }

        Ok(emails)
    }

    /// 按扩展名统计根树中的语言占比，返回字节数从高到低的语言列表。
    pub fn languages(
        repo_path: &Path,
        revision: Option<&str>,
        limit: usize,
    ) -> Result<Vec<LanguageInfo>, AppError> {
        let repository = Self::open(repo_path)?;
        let Some(commit) = Self::resolve_commit(&repository, revision)? else {
            return Ok(Vec::new());
        };
        let tree = commit
            .tree()
            .map_err(|error| AppError::Internal(format!("根目录读取失败: {error}")))?;
        let entries = tree
            .traverse()
            .breadthfirst
            .files()
            .map_err(|error| AppError::Internal(format!("文件遍历失败: {error}")))?;

        let mut totals: HashMap<&'static str, usize> = HashMap::new();
        for entry in entries.into_iter().take(MAX_LANGUAGE_FILES) {
            let path = entry.filepath.to_string();
            let Some(language) = Self::language_of(&path) else {
                continue;
            };
            let Ok(object) = repository.find_object(entry.oid) else {
                continue;
            };
            *totals.entry(language).or_insert(0) += object.data.len();
        }

        let mut languages: Vec<LanguageInfo> = totals
            .into_iter()
            .map(|(name, bytes)| LanguageInfo {
                name: name.to_string(),
                bytes,
            })
            .collect();
        languages.sort_by(|left, right| right.bytes.cmp(&left.bytes));
        languages.truncate(limit);
        Ok(languages)
    }

    /// 按文件扩展名推断语言名，未知扩展名返回 `None`。
    fn language_of(path: &str) -> Option<&'static str> {
        let name = path.rsplit('/').next().unwrap_or(path);
        let lower = name.to_lowercase();
        let file = lower.as_str();
        let extension = lower.rsplit('.').next().unwrap_or_default();

        let language = match (file, extension) {
            ("cargo.lock", _) | ("cargo.toml", _) => "TOML",
            ("dockerfile", _) | ("makefile", _) => "Other",
            (_, "rs") => "Rust",
            (_, "ts") => "TypeScript",
            (_, "tsx") => "TSX",
            (_, "js" | "mjs" | "cjs") => "JavaScript",
            (_, "svelte") => "Svelte",
            (_, "vue") => "Vue",
            (_, "css") => "CSS",
            (_, "scss" | "sass") => "SCSS",
            (_, "html" | "htm") => "HTML",
            (_, "json") => "JSON",
            (_, "md" | "markdown") => "Markdown",
            (_, "toml") => "TOML",
            (_, "yaml" | "yml") => "YAML",
            (_, "sh" | "bash" | "zsh") => "Shell",
            (_, "py") => "Python",
            (_, "go") => "Go",
            (_, "java") => "Java",
            (_, "kt") => "Kotlin",
            (_, "swift") => "Swift",
            (_, "c" | "h") => "C",
            (_, "cc" | "cpp" | "hpp") => "C++",
            (_, "cs") => "C#",
            (_, "rb") => "Ruby",
            (_, "php") => "PHP",
            (_, "sql") => "SQL",
            (_, "svg" | "png" | "jpg" | "jpeg" | "gif" | "webp" | "ico") => "Image",
            (_, "lock") => "Lockfile",
            _ => return None,
        };

        Some(language)
    }

    /// 读取缓存并反序列化，未命中或解析失败时返回 `None`。
    pub(crate) fn cached<T: serde::de::DeserializeOwned>(cache_key: &str) -> Option<T> {
        serde_json::from_str(&cache::get(cache_key)?).ok()
    }

    /// 序列化后写入缓存，失败时忽略。
    pub(crate) fn remember<T: Serialize>(cache_key: &str, value: &T) {
        if let Ok(json) = serde_json::to_string(value) {
            cache::put(cache_key, json);
        }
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

        let cache_key = cache::key(&[
            repo_path.to_string_lossy().as_ref(),
            &commit.id.to_string(),
            "tree",
            directory,
        ]);
        if let Some(cached) = Self::cached::<TreeResponse>(&cache_key) {
            return Ok(cached);
        }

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
                last_commit: None,
            });
        }

        Self::annotate_last_commits(&repository, commit.id, &mut entries);

        entries.sort_by(|left, right| match (left.kind, right.kind) {
            (TreeEntryKind::Tree, TreeEntryKind::Blob) => std::cmp::Ordering::Less,
            (TreeEntryKind::Blob, TreeEntryKind::Tree) => std::cmp::Ordering::Greater,
            _ => left.name.to_lowercase().cmp(&right.name.to_lowercase()),
        });

        let response = TreeResponse {
            path: directory.to_string(),
            entries,
        };
        Self::remember(&cache_key, &response);

        Ok(response)
    }

    /// 为目录项补上最后修改它的提交。
    ///
    /// 逐个比较提交与其第一父提交的树差异，命中条目路径后即停止。
    /// 最多扫描 100 个提交或 30000 条变更路径，避免大仓库拖慢目录加载；
    /// 扫描过程失败时保留 `None`，不影响目录返回。
    fn annotate_last_commits(
        repository: &gix::Repository,
        start: gix::ObjectId,
        entries: &mut [TreeEntryInfo],
    ) {
        let mut pending: HashMap<String, usize> = entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.kind == TreeEntryKind::Blob)
            .map(|(index, entry)| (entry.path.clone(), index))
            .collect();

        // 目录命其下任一文件的改动，单独跟踪以便整棵子树复用同一个提交。
        let mut pending_dirs: Vec<(String, usize)> = entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.kind == TreeEntryKind::Tree)
            .map(|(index, entry)| (entry.path.clone(), index))
            .collect();

        if pending.is_empty() && pending_dirs.is_empty() {
            return;
        }

        let Ok(walk) = repository.rev_walk([start]).all() else {
            return;
        };

        let empty_tree = repository.empty_tree();
        let mut commit_budget = 100usize;

        for info in walk {
            if (pending.is_empty() && pending_dirs.is_empty()) || commit_budget == 0 {
                break;
            }
            commit_budget -= 1;

            let Ok(info) = info else { break };
            let Ok(commit) = info.object() else { break };
            let Ok(tree) = commit.tree() else { break };

            let parent_tree = commit
                .parent_ids()
                .next()
                .and_then(|id| id.object().ok())
                .and_then(|object| object.try_into_commit().ok())
                .and_then(|parent| parent.tree().ok());
            let previous = parent_tree.as_ref().unwrap_or(&empty_tree);

            let Ok(author) = commit.author() else { break };
            let summary = CommitSummary {
                short_id: commit.id.to_string().chars().take(8).collect(),
                title: commit
                    .message_raw()
                    .map(|message| message.to_string())
                    .unwrap_or_default()
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .to_string(),
                author_name: author.name.to_string(),
                committed_at: commit
                    .time()
                    .map(|time| timestamp_to_rfc3339(time.seconds as i64))
                    .unwrap_or_default(),
            };

            let Ok(mut platform) = tree.changes() else { break };
            platform.options(|options| {
                options.track_path();
                options.track_rewrites(None);
            });

            let _ = platform.for_each_to_obtain_tree(previous, |change| {
                let location = match change {
                    Change::Addition { location, .. }
                    | Change::Deletion { location, .. }
                    | Change::Modification { location, .. }
                    | Change::Rewrite { location, .. } => location,
                };
                let path = location.to_str_lossy().into_owned();

                if let Some(index) = pending.remove(&path) {
                    entries[index].last_commit = Some(summary.clone());
                }

                // 目录内的文件变动同样代表该目录的最新改动。
                let mut matched = Vec::new();
                for (position, (directory, _)) in pending_dirs.iter().enumerate() {
                    let inside = path
                        .strip_prefix(directory)
                        .is_some_and(|rest| rest.starts_with('/'));
                    if inside || path == *directory {
                        matched.push(position);
                    }
                }
                for position in matched.into_iter().rev() {
                    let (_, index) = pending_dirs.remove(position);
                    entries[index].last_commit = Some(summary.clone());
                }

                Ok::<_, std::convert::Infallible>(std::ops::ControlFlow::Continue(()))
            });
        }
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

        let cache_key = cache::key(&[
            repo_path.to_string_lossy().as_ref(),
            &commit.id.to_string(),
            "blob",
            file_path,
        ]);
        if let Some(cached) = Self::cached::<BlobInfo>(&cache_key) {
            return Ok(cached);
        }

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

        let info = BlobInfo {
            path: file_path.to_string(),
            name: Path::new(file_path)
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| file_path.to_string()),
            content,
            size,
            is_binary,
            truncated,
        };
        Self::remember(&cache_key, &info);

        Ok(info)
    }

    /// 读取仓库根目录的 README。
    pub fn readme(repo_path: &Path, revision: Option<&str>) -> Result<Option<BlobInfo>, AppError> {
        let repository = Self::open(repo_path)?;
        let Some(commit) = Self::resolve_commit(&repository, revision)? else {
            return Ok(None);
        };

        let cache_key = cache::key(&[
            repo_path.to_string_lossy().as_ref(),
            &commit.id.to_string(),
            "readme",
        ]);
        if let Some(cached) = Self::cached::<Option<BlobInfo>>(&cache_key) {
            return Ok(cached);
        }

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

        let result = match candidates.first() {
            Some(name) => Self::blob(repo_path, revision, name).map(Some)?,
            None => None,
        };
        Self::remember(&cache_key, &result);

        Ok(result)
    }

    /// 打开裸仓库。
    pub(crate) fn open(repo_path: &Path) -> Result<gix::Repository, AppError> {
        gix::open(repo_path).map_err(|error| AppError::Internal(format!("打开仓库失败: {error}")))
    }

    /// 解析版本号；未指定时使用 HEAD。
    pub(crate) fn resolve_commit<'repo>(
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
            // 轻量标签直接指向提交，附注标签需要先剥离到提交。
            Some(id) => repository
                .find_object(id)
                .map_err(|error| AppError::Internal(format!("对象查找失败: {error}")))
                .and_then(|object| {
                    object
                        .peel_to_kind(gix::object::Kind::Commit)
                        .map(|object| object.into_commit())
                        .map_err(|error| AppError::Internal(format!("提交查找失败: {error}")))
                })
                .map(Some),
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
