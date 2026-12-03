//! Git 相关能力。
//!
//! - [`browser`]：基于 gix 的只读仓库浏览；
//! - Smart HTTP 传输层直接使用 `gitserver-core` 与 `gitserver-http`。

pub mod browser;

pub use browser::{BlobInfo, BranchInfo, CommitInfo, GitBrowser, TreeResponse};
