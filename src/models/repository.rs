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
    /// 自定义 LOGO 外链地址，为空时使用默认图标。
    #[serde(default)]
    pub logo_url: Option<String>,
    /// 主页地址，为空表示未填写。
    #[serde(default)]
    pub website: Option<String>,
    /// 主题标签，受数量与字符集限制。
    #[serde(default)]
    pub topics: Vec<String>,
    /// 历史仓库名，用于旧地址回落查询。
    #[serde(default)]
    pub previous_names: Vec<String>,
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
            logo_url: self.logo_url.clone(),
            website: self.website.clone(),
            topics: self.topics.clone(),
            clone_url: format!("{base_url}/{}/{}.git", self.owner, self.name),
            web_path: format!("/{}/{}", self.owner, self.name),
        }
    }
}

/// 项目 LOGO 上传图片。
///
/// 单独存放，仓库文档只保留 `logo_url`，避免仓库列表携带大段 Base64。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoLogo {
    /// 主键，与仓库 ID 相同。
    #[serde(rename = "_id")]
    pub id: String,
    /// MIME 类型。
    pub mime: String,
    /// Base64 图片数据。
    pub data: String,
    /// 更新时间，RFC3339。
    pub updated_at: String,
}

impl RepoLogo {
    /// 转换为数据库文档。
    pub fn to_document(&self) -> Result<nodblite::Document, AppError> {
        let value = serde_json::to_value(self)?;
        Ok(nodblite::Document::from_value(value)?)
    }

    /// 从数据库文档转换。
    pub fn from_document(map: Map<String, Value>) -> Result<Self, AppError> {
        Ok(serde_json::from_value(Value::Object(map))?)
    }

    /// 校验 data URL 并构造待保存的记录。
    pub fn parse(repo_id: &str, data_url: &str, updated_at: String) -> Result<Self, AppError> {
        let image = crate::models::avatar::parse_image_data_url(data_url)?;
        Ok(Self {
            id: repo_id.to_string(),
            mime: image.mime,
            data: image.data,
            updated_at,
        })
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
    /// 自定义 LOGO 外链地址。
    pub logo_url: Option<String>,
    /// 主页地址。
    pub website: Option<String>,
    /// 主题标签。
    pub topics: Vec<String>,
    /// HTTP clone 地址。
    pub clone_url: String,
    /// Web 访问路径。
    pub web_path: String,
}
