//! 仓库模型。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::AppError;

/// 仓库可见性。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    /// 公开仓库，匿名用户可读取。
    Public,
    /// 私有仓库，仅所有者可读取。
    Private,
}

impl Default for Visibility {
    fn default() -> Self {
        Self::Private
    }
}

/// 仓库持久化模型。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Repository {
    /// 主键。
    #[serde(rename = "_id")]
    pub id: String,
    /// 所有者用户名。
    pub owner: String,
    /// 仓库名，不含 `.git`。
    pub name: String,
    /// 仓库描述。
    #[serde(default)]
    pub description: String,
    /// 可见性。
    #[serde(default)]
    pub visibility: Visibility,
    /// 默认分支。
    pub default_branch: String,
    /// 创建时间。
    pub created_at: String,
    /// 最后更新时间。
    pub updated_at: String,
    /// 最后一次推送时间。
    #[serde(default)]
    pub pushed_at: Option<String>,
}

impl Repository {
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
    pub fn view(&self, base_url: &str) -> RepositoryView {
        RepositoryView {
            id: self.id.clone(),
            owner: self.owner.clone(),
            name: self.name.clone(),
            description: self.description.clone(),
            visibility: self.visibility,
            default_branch: self.default_branch.clone(),
            created_at: self.created_at.clone(),
            updated_at: self.updated_at.clone(),
            pushed_at: self.pushed_at.clone(),
            clone_url: format!("{base_url}/{}/{}.git", self.owner, self.name),
            web_path: format!("/{}/{}", self.owner, self.name),
        }
    }
}

/// 仓库对外视图。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepositoryView {
    /// 主键。
    pub id: String,
    /// 所有者。
    pub owner: String,
    /// 仓库名。
    pub name: String,
    /// 描述。
    pub description: String,
    /// 可见性。
    pub visibility: Visibility,
    /// 默认分支。
    pub default_branch: String,
    /// 创建时间。
    pub created_at: String,
    /// 更新时间。
    pub updated_at: String,
    /// 最后推送时间。
    pub pushed_at: Option<String>,
    /// HTTP clone 地址。
    pub clone_url: String,
    /// Web 访问路径。
    pub web_path: String,
}
