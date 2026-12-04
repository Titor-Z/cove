//! 发行模型。
//!
//! 发行是平台数据，挂在 Git 标签之上：标签是代码快照，发行是快照对应的
//! 版本说明、预发布标记与发布时间。标签被删除后发行保留为草稿。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::AppError;

/// 发行持久化模型。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Release {
    /// 主键。
    #[serde(rename = "_id")]
    pub id: String,
    /// 所属仓库主键。
    pub repo_id: String,
    /// 关联的标签名。
    pub tag_name: String,
    /// 发行标题。
    pub name: String,
    /// 发行说明，Markdown 原文。
    #[serde(default)]
    pub body: String,
    /// 是否为预发布。
    #[serde(default)]
    pub is_prerelease: bool,
    /// 是否为草稿，草稿不在列表与详情中公开。
    #[serde(default)]
    pub is_draft: bool,
    /// 创建者用户名。
    pub author: String,
    /// 创建时间。
    pub created_at: String,
    /// 更新时间。
    pub updated_at: String,
}

impl Release {
    /// 转换为数据库文档。
    pub fn to_document(&self) -> Result<nodblite::Document, AppError> {
        let value = serde_json::to_value(self)?;
        Ok(nodblite::Document::from_value(value)?)
    }

    /// 从数据库文档转换。
    pub fn from_document(map: Map<String, Value>) -> Result<Self, AppError> {
        Ok(serde_json::from_value(Value::Object(map))?)
    }

    /// 转换为对外视图。
    pub fn view(&self, owner: &str, repo: &str) -> ReleaseView {
        ReleaseView {
            tag_name: self.tag_name.clone(),
            name: self.name.clone(),
            body: self.body.clone(),
            is_prerelease: self.is_prerelease,
            is_draft: self.is_draft,
            author: self.author.clone(),
            created_at: self.created_at.clone(),
            updated_at: self.updated_at.clone(),
            web_path: format!(
                "/{owner}/{repo}/-/releases/{}",
                urlencoded(&self.tag_name)
            ),
        }
    }
}

/// 发行对外视图。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseView {
    /// 关联标签名。
    pub tag_name: String,
    /// 标题。
    pub name: String,
    /// 发行说明。
    pub body: String,
    /// 是否为预发布。
    pub is_prerelease: bool,
    /// 是否为草稿。
    pub is_draft: bool,
    /// 创建者。
    pub author: String,
    /// 创建时间。
    pub created_at: String,
    /// 更新时间。
    pub updated_at: String,
    /// 发行详情路径。
    pub web_path: String,
}

/// 对标签名做路径编码，保留 `/` 之外的分隔符语义。
fn urlencoded(value: &str) -> String {
    value
        .split('/')
        .map(urlencode_segment)
        .collect::<Vec<_>>()
        .join("/")
}

/// 编码单个路径片段。
fn urlencode_segment(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}
