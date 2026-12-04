//! 提交改动与两提交对比。
//!
//! 行级差异在服务端计算，前端只负责渲染；结果按提交寻址缓存。
//! 所有方法在同步上下文中执行，调用方应放入 `spawn_blocking`。

use std::path::Path;

use gix::bstr::ByteSlice;
use gix::diff::blob::{
    Algorithm, UnifiedDiff,
    intern::InternedInput,
    unified_diff::{ConsumeHunk, ContextSize, DiffLineKind, HunkHeader},
};
use gix::object::tree::diff::ChangeDetached;
use serde::{Deserialize, Serialize};

use crate::{
    error::AppError,
    git::{GitBrowser, cache},
    util::timestamp_to_rfc3339,
};

/// 单个文件的改动类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileStatus {
    /// 新增。
    Added,
    /// 删除。
    Deleted,
    /// 修改。
    Modified,
    /// 重命名。
    Renamed,
}

/// 差异行的类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LineKind {
    /// 上下文行。
    Context,
    /// 新增行。
    Addition,
    /// 删除行。
    Deletion,
}

/// 一行差异内容。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffLine {
    /// 行类型。
    pub kind: LineKind,
    /// 行文本，不含换行符。
    pub text: String,
}

/// 一个差异区块。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffHunk {
    /// 旧文件起始行，1 起算。
    pub before_start: u32,
    /// 旧文件行数。
    pub before_len: u32,
    /// 新文件起始行，1 起算。
    pub after_start: u32,
    /// 新文件行数。
    pub after_len: u32,
    /// 区块内的行。
    pub lines: Vec<DiffLine>,
}

/// 单个文件的差异。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileDiff {
    /// 文件路径；删除时为旧路径。
    pub path: String,
    /// 重命名前的路径。
    #[serde(default)]
    pub previous_path: Option<String>,
    /// 改动类型。
    pub status: FileStatus,
    /// 是否为二进制文件。
    pub binary: bool,
    /// 文件过大或差异行数超限，未完整返回。
    pub truncated: bool,
    /// 新增行数。
    pub additions: usize,
    /// 删除行数。
    pub deletions: usize,
    /// 差异区块。
    pub hunks: Vec<DiffHunk>,
}

/// 提交元信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffCommit {
    /// 完整提交 ID。
    pub id: String,
    /// 短提交 ID。
    pub short_id: String,
    /// 提交标题与正文。
    pub message: String,
    /// 作者名。
    pub author_name: String,
    /// 提交时间，RFC3339。
    pub committed_at: String,
}

/// 差异响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffResponse {
    /// 基准提交，根提交时为空。
    #[serde(default)]
    pub base: Option<DiffCommit>,
    /// 目标提交。
    pub head: DiffCommit,
    /// 文件差异列表。
    pub files: Vec<FileDiff>,
    /// 全部新增行数。
    pub additions: usize,
    /// 全部删除行数。
    pub deletions: usize,
    /// 文件数量超出上限，仅返回部分结果。
    pub truncated: bool,
}

/// 单次请求最多比较的文件数。
const MAX_FILES: usize = 200;
/// 参与行级差异的单文件最大字节数。
const MAX_DIFF_BYTES: usize = 512 * 1024;
/// 单文件最多返回的差异行数。
const MAX_LINES_PER_FILE: usize = 4000;

impl GitBrowser {
    /// 计算单个提交相对第一父提交的改动。
    pub fn commit_diff(
        repo_path: &Path,
        revision: Option<&str>,
        context: u32,
    ) -> Result<DiffResponse, AppError> {
        let repository = Self::open(repo_path)?;
        let Some(head) = Self::resolve_commit(&repository, revision)? else {
            return Err(AppError::NotFound("仓库暂无提交".to_string()));
        };

        let cache_key = cache::key(&[
            repo_path.to_string_lossy().as_ref(),
            &head.id.to_string(),
            "commit-diff",
            &context.to_string(),
        ]);
        if let Some(cached) = Self::cached::<DiffResponse>(&cache_key) {
            return Ok(cached);
        }

        let base = head
            .parent_ids()
            .next()
            .and_then(|id| id.object().ok())
            .and_then(|object| object.try_into_commit().ok());

        let response = Self::diff_commits(&repository, base.as_ref(), &head, context)?;
        Self::remember(&cache_key, &response);

        Ok(response)
    }

    /// 计算两个提交之间的改动；基准缺省为目标的第一个父提交。
    pub fn compare(
        repo_path: &Path,
        base_revision: Option<&str>,
        head_revision: Option<&str>,
        context: u32,
        merge_base: bool,
    ) -> Result<DiffResponse, AppError> {
        let repository = Self::open(repo_path)?;
        let head = match Self::resolve_commit(&repository, head_revision)? {
            Some(commit) => commit,
            None => {
                return Err(AppError::NotFound(match head_revision {
                    Some(revision) if !revision.is_empty() => format!("提交 {revision} 不存在"),
                    _ => "仓库暂无提交".to_string(),
                }));
            }
        };

        let base = match base_revision.filter(|value| !value.is_empty()) {
            Some(revision) => match Self::resolve_commit(&repository, Some(revision))? {
                Some(commit) => Some(commit),
                None => return Err(AppError::BadRequest(format!("基准提交 {revision} 不存在"))),
            },
            None => head
                .parent_ids()
                .next()
                .and_then(|id| id.object().ok())
                .and_then(|object| object.try_into_commit().ok()),
        };

        // 三点语法：以两个提交的共同祖先作为基准。
        let base = match (merge_base, base.as_ref()) {
            (true, Some(commit)) => {
                let ancestor = repository
                    .merge_base(commit.id, head.id)
                    .map_err(|error| AppError::BadRequest(format!("找不到共同祖先: {error}")))?;
                Some(
                    ancestor
                        .object()
                        .map_err(|error| {
                            AppError::Internal(format!("共同祖先读取失败: {error}"))
                        })?
                        .into_commit(),
                )
            }
            (_, base) => base.cloned(),
        };

        let base_id = base
            .as_ref()
            .map(|commit| commit.id.to_string())
            .unwrap_or_default();
        let cache_key = cache::key(&[
            repo_path.to_string_lossy().as_ref(),
            &base_id,
            &head.id.to_string(),
            "compare-diff",
            &context.to_string(),
            &merge_base.to_string(),
        ]);
        if let Some(cached) = Self::cached::<DiffResponse>(&cache_key) {
            return Ok(cached);
        }

        let response = Self::diff_commits(&repository, base.as_ref(), &head, context)?;
        Self::remember(&cache_key, &response);

        Ok(response)
    }

    /// 比较两棵树并生成结构化差异。
    fn diff_commits(
        repository: &gix::Repository,
        base: Option<&gix::Commit<'_>>,
        head: &gix::Commit<'_>,
        context: u32,
    ) -> Result<DiffResponse, AppError> {
        let base_tree = match base {
            Some(commit) => Some(
                commit
                    .tree()
                    .map_err(|error| AppError::Internal(format!("基准目录读取失败: {error}")))?,
            ),
            None => None,
        };
        let head_tree = head
            .tree()
            .map_err(|error| AppError::Internal(format!("目标目录读取失败: {error}")))?;

        let changes = repository
            .diff_tree_to_tree(base_tree.as_ref(), &head_tree, None)
            .map_err(|error| AppError::Internal(format!("树比较失败: {error}")))?;

        let mut files = Vec::new();
        let mut additions = 0usize;
        let mut deletions = 0usize;
        let mut truncated = false;

        for change in changes {
            if files.len() >= MAX_FILES {
                truncated = true;
                break;
            }

            let Some(file) = Self::file_diff(repository, &change, context)? else {
                continue;
            };

            additions += file.additions;
            deletions += file.deletions;
            files.push(file);
        }

        Ok(DiffResponse {
            base: match base {
                Some(commit) => Some(Self::diff_commit(commit)?),
                None => None,
            },
            head: Self::diff_commit(head)?,
            files,
            additions,
            deletions,
            truncated,
        })
    }

    /// 把单个变更转换为文件差异。
    fn file_diff(
        repository: &gix::Repository,
        change: &ChangeDetached,
        context: u32,
    ) -> Result<Option<FileDiff>, AppError> {
        // 目录不作为文件差异返回，其下文件会各自出现在列表里。
        let is_tree = match change {
            ChangeDetached::Addition { entry_mode, .. }
            | ChangeDetached::Deletion { entry_mode, .. } => entry_mode.is_tree(),
            ChangeDetached::Modification {
                entry_mode,
                previous_entry_mode,
                ..
            }
            | ChangeDetached::Rewrite {
                entry_mode,
                source_entry_mode: previous_entry_mode,
                ..
            } => entry_mode.is_tree() || previous_entry_mode.is_tree(),
        };
        if is_tree {
            return Ok(None);
        }

        let (path, previous_path, status, before_id, after_id) = match change {
            ChangeDetached::Addition { id, location, .. } => (
                location.to_str_lossy().into_owned(),
                None,
                FileStatus::Added,
                None,
                Some(*id),
            ),
            ChangeDetached::Deletion {
                id, location, ..
            } => (
                location.to_str_lossy().into_owned(),
                None,
                FileStatus::Deleted,
                Some(*id),
                None,
            ),
            ChangeDetached::Modification {
                previous_id,
                id,
                location,
                ..
            } => (
                location.to_str_lossy().into_owned(),
                None,
                FileStatus::Modified,
                Some(*previous_id),
                Some(*id),
            ),
            ChangeDetached::Rewrite {
                source_id,
                source_location,
                id,
                location,
                ..
            } => (
                location.to_str_lossy().into_owned(),
                Some(source_location.to_str_lossy().into_owned()),
                FileStatus::Renamed,
                Some(*source_id),
                Some(*id),
            ),
        };

        let before = Self::blob_text(repository, before_id)?;
        let after = Self::blob_text(repository, after_id)?;

        // 任一侧缺失可读文本时按二进制处理，只报告路径与类型。
        let (before_text, after_text) = match (before, after) {
            (Some(before), Some(after)) => (before, after),
            _ => {
                return Ok(Some(FileDiff {
                    path,
                    previous_path,
                    status,
                    binary: true,
                    truncated: false,
                    additions: 0,
                    deletions: 0,
                    hunks: Vec::new(),
                }));
            }
        };

        let mut collector = HunkCollector::default();
        let input = InternedInput::new(before_text.as_str(), after_text.as_str());
        let _ = gix::diff::blob::diff(
            Algorithm::Histogram,
            &input,
            UnifiedDiff::new(&input, &mut collector, ContextSize::symmetrical(context)),
        );

        let (hunks, additions, deletions, truncated) = collector.finish();
        Ok(Some(FileDiff {
            path,
            previous_path,
            status,
            binary: false,
            truncated,
            additions,
            deletions,
            hunks,
        }))
    }

    /// 读取对象对应的文本内容；非文本或读取失败时返回 `None`。
    fn blob_text(
        repository: &gix::Repository,
        id: Option<gix::ObjectId>,
    ) -> Result<Option<String>, AppError> {
        let Some(id) = id else { return Ok(Some(String::new())) };

        let object = match repository.find_object(id) {
            Ok(object) => object,
            Err(_) => return Ok(None),
        };
        let Ok(blob) = object.try_into_blob() else {
            return Ok(None);
        };
        if blob.data.len() > MAX_DIFF_BYTES || blob.data.contains(&0) {
            return Ok(None);
        }

        Ok(std::str::from_utf8(&blob.data).ok().map(|text| text.to_string()))
    }

    /// 生成提交元信息。
    fn diff_commit(commit: &gix::Commit<'_>) -> Result<DiffCommit, AppError> {
        let author = commit
            .author()
            .map_err(|error| AppError::Internal(format!("作者信息解析失败: {error}")))?;

        Ok(DiffCommit {
            id: commit.id.to_string(),
            short_id: commit.id.to_string().chars().take(8).collect(),
            message: commit
                .message_raw()
                .map(|message| message.to_string())
                .unwrap_or_default()
                .trim()
                .to_string(),
            author_name: author.name.to_string(),
            committed_at: commit
                .time()
                .map(|time| timestamp_to_rfc3339(time.seconds as i64))
                .unwrap_or_default(),
        })
    }
}

/// 收集差异区块，并限制单个文件的输出规模。
#[derive(Default)]
struct HunkCollector {
    /// 已生成的区块。
    hunks: Vec<DiffHunk>,
    /// 新增行数。
    additions: usize,
    /// 删除行数。
    deletions: usize,
    /// 已输出的行数。
    lines: usize,
    /// 是否因超出上限被截断。
    truncated: bool,
}

impl ConsumeHunk for &mut HunkCollector {
    type Out = ();

    fn consume_hunk(
        &mut self,
        header: HunkHeader,
        lines: &[(DiffLineKind, &[u8])],
    ) -> std::io::Result<()> {
        if self.truncated || self.lines >= MAX_LINES_PER_FILE {
            self.truncated = true;
            return Ok(());
        }

        let mut rendered = Vec::with_capacity(lines.len());
        for (kind, content) in lines {
            if self.lines >= MAX_LINES_PER_FILE {
                self.truncated = true;
                break;
            }
            self.lines += 1;

            let kind = match kind {
                DiffLineKind::Context => LineKind::Context,
                DiffLineKind::Add => {
                    self.additions += 1;
                    LineKind::Addition
                }
                DiffLineKind::Remove => {
                    self.deletions += 1;
                    LineKind::Deletion
                }
            };

            rendered.push(DiffLine {
                kind,
                text: content.to_str_lossy().trim_end_matches(['\r', '\n']).to_string(),
            });
        }

        self.hunks.push(DiffHunk {
            before_start: header.before_hunk_start,
            before_len: header.before_hunk_len,
            after_start: header.after_hunk_start,
            after_len: header.after_hunk_len,
            lines: rendered,
        });

        Ok(())
    }

    fn finish(self) {}
}

impl HunkCollector {
    /// 取出结果。
    fn finish(self) -> (Vec<DiffHunk>, usize, usize, bool) {
        (self.hunks, self.additions, self.deletions, self.truncated)
    }
}
