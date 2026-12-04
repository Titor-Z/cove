//! 用户头像模型。
//!
//! 头像有三种状态：默认首字母、本地生成、上传图片。
//! 上传图片单独存放在 `avatars` 集合，用户文档只保存版本号，
//! 避免用户列表与认证接口携带大段 data URL。

use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::AppError;

/// 支持的头像风格白名单，需与前端保持一致。
pub const AVATAR_STYLES: &[&str] = &[
    "adventurer",
    "avataaars",
    "big-smile",
    "bottts",
    "fun-emoji",
    "lorelei",
    "micah",
    "notionists",
    "open-peeps",
    "personas",
    "pixel-art",
    "thumbs",
];

/// 允许保存的生成头像选项键。
const ALLOWED_OPTION_KEYS: &[&str] = &[
    "accessories",
    "accessoriesColor",
    "backgroundColor",
    "backgroundType",
    "baseColor",
    "body",
    "bodyIcon",
    "clothesColor",
    "clothing",
    "clothingColor",
    "earrings",
    "eyebrows",
    "eyebrowsColor",
    "eyes",
    "eyesColor",
    "face",
    "facialHair",
    "facialHairColor",
    "gesture",
    "glasses",
    "glassesColor",
    "hair",
    "hairColor",
    "hat",
    "hatColor",
    "head",
    "mouth",
    "mouthColor",
    "nose",
    "shapeColor",
    "shirtColor",
    "skinColor",
    "texture",
    "top",
];

/// 各风格允许保存的选项键，需与前端 `avatar-styles.js` 保持一致。
fn style_option_keys(style: &str) -> &'static [&'static str] {
    match style {
        "adventurer" => &["hair", "eyes", "mouth", "glasses", "hairColor", "skinColor"],
        "avataaars" => &[
            "top",
            "clothing",
            "clothesColor",
            "eyes",
            "mouth",
            "hairColor",
            "skinColor",
        ],
        "big-smile" => &[
            "hair",
            "eyes",
            "mouth",
            "accessories",
            "hairColor",
            "skinColor",
        ],
        "bottts" => &["top", "face", "eyes", "mouth", "texture", "baseColor"],
        "fun-emoji" => &["eyes", "mouth"],
        "lorelei" => &["hair", "eyes", "mouth", "glasses", "hairColor", "skinColor"],
        "micah" => &[
            "hair",
            "eyebrows",
            "eyes",
            "mouth",
            "hairColor",
            "shirtColor",
        ],
        "notionists" => &["hair", "eyes", "glasses", "body", "bodyIcon", "gesture"],
        "open-peeps" => &["head", "face", "accessories", "clothingColor", "skinColor"],
        "personas" => &["hair", "body", "eyes", "mouth", "hairColor", "skinColor"],
        "pixel-art" => &[
            "hair",
            "eyes",
            "mouth",
            "clothing",
            "hat",
            "hairColor",
            "skinColor",
        ],
        "thumbs" => &["face", "eyes", "mouth", "shapeColor", "eyesColor"],
        _ => &[],
    }
}

/// 所有生成风格共享的选项键。
const SHARED_OPTION_KEYS: &[&str] = &["backgroundColor", "backgroundType"];

/// 单个生成头像最多保存的选项数量。
const MAX_OPTIONS: usize = 16;

/// 单个选项最多携带的候选值数量。
const MAX_OPTION_VALUES: usize = 4;

/// 单个选项值最大字符数。
const MAX_OPTION_VALUE_LEN: usize = 64;

/// 生成头像选项序列化后的最大字节数。
const MAX_OPTIONS_BYTES: usize = 4096;

/// 上传头像允许的 data URL 前缀。
const IMAGE_PREFIXES: &[&str] = &[
    "data:image/webp;base64,",
    "data:image/png;base64,",
    "data:image/jpeg;base64,",
];

/// 上传头像 data URL 最大字符数。
const MAX_DATA_URL_LEN: usize = 300_000;

/// 用户头像配置。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Avatar {
    /// 默认首字母色块。
    #[default]
    Initials,
    /// 本地生成的风格头像。
    Generated {
        /// 风格名称。
        style: String,
        /// 生成种子。
        seed: String,
        /// 风格选项，键名受白名单限制。
        #[serde(default)]
        options: Map<String, Value>,
    },
    /// 上传图片，版本号用于 URL 缓存失效。
    Upload {
        /// 图片版本。
        version: String,
    },
}

impl Avatar {
    /// 校验并规范化头像配置。
    pub fn normalize(&self) -> Result<Self, AppError> {
        match self {
            Self::Initials => Ok(Self::Initials),
            Self::Generated {
                style,
                seed,
                options,
            } => {
                if !AVATAR_STYLES.contains(&style.as_str()) {
                    return Err(AppError::BadRequest("不支持的头像风格".to_string()));
                }

                let seed = seed.trim();
                if seed.is_empty() || seed.chars().count() > 64 {
                    return Err(AppError::BadRequest(
                        "头像种子长度必须在 1 到 64 个字符之间".to_string(),
                    ));
                }

                validate_style_options(style, options)?;
                validate_options(options)?;

                Ok(Self::Generated {
                    style: style.clone(),
                    seed: seed.to_string(),
                    options: options.clone(),
                })
            }
            Self::Upload { version } => Ok(Self::Upload {
                version: version.clone(),
            }),
        }
    }

    /// 转换为对外视图。
    pub fn view(&self, username: &str) -> AvatarView {
        match self {
            Self::Initials => AvatarView {
                kind: AvatarKind::Initials,
                style: None,
                seed: None,
                options: Map::new(),
                url: None,
            },
            Self::Generated {
                style,
                seed,
                options,
            } => AvatarView {
                kind: AvatarKind::Generated,
                style: Some(style.clone()),
                seed: Some(seed.clone()),
                options: options.clone(),
                url: None,
            },
            Self::Upload { version } => AvatarView {
                kind: AvatarKind::Upload,
                style: None,
                seed: None,
                options: Map::new(),
                url: Some(format!("/api/users/{username}/avatar?v={version}")),
            },
        }
    }
}

/// 头像类型。
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AvatarKind {
    /// 首字母。
    Initials,
    /// 本地生成。
    Generated,
    /// 上传图片。
    Upload,
}

/// 头像对外视图。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvatarView {
    /// 头像类型。
    pub kind: AvatarKind,
    /// 生成风格。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// 生成种子。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<String>,
    /// 风格选项。
    #[serde(skip_serializing_if = "Map::is_empty")]
    pub options: Map<String, Value>,
    /// 上传图片地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// 头像更新请求体。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum AvatarUpdate {
    /// 恢复默认首字母。
    Initials,
    /// 使用本地生成头像。
    Generated {
        /// 风格名称。
        style: String,
        /// 生成种子。
        seed: String,
        /// 风格选项，键名受白名单限制。
        #[serde(default)]
        options: Map<String, Value>,
    },
    /// 上传图片。
    Upload {
        /// 图片 data URL。
        data_url: String,
    },
}

/// 已校验的上传图片。
#[derive(Debug, Clone)]
pub struct UploadedAvatar {
    /// MIME 类型。
    pub mime: String,
    /// 去除前缀后的 Base64 数据。
    pub data: String,
}

impl AvatarUpdate {
    /// 校验请求并拆分为头像配置与可选上传图片。
    pub fn validate(self) -> Result<(Avatar, Option<UploadedAvatar>), AppError> {
        match self {
            Self::Initials => Ok((Avatar::Initials, None)),
            Self::Generated {
                style,
                seed,
                options,
            } => {
                let avatar = Avatar::Generated {
                    style,
                    seed,
                    options,
                }
                .normalize()?;
                Ok((avatar, None))
            }
            Self::Upload { data_url } => {
                let uploaded = parse_image_data_url(&data_url)?;
                let version = nodblite::document::ObjectId::generate();
                Ok((Avatar::Upload { version }, Some(uploaded)))
            }
        }
    }
}

/// 校验选项键是否属于该风格或共享选项。
fn validate_style_options(style: &str, options: &Map<String, Value>) -> Result<(), AppError> {
    let allowed = style_option_keys(style);
    for key in options.keys() {
        if !allowed.contains(&key.as_str()) && !SHARED_OPTION_KEYS.contains(&key.as_str()) {
            return Err(AppError::BadRequest(format!(
                "头像风格 {style} 不支持选项 {key}"
            )));
        }
    }
    Ok(())
}

/// 校验生成头像的风格选项。
fn validate_options(options: &Map<String, Value>) -> Result<(), AppError> {
    if options.len() > MAX_OPTIONS {
        return Err(AppError::BadRequest("头像选项过多".to_string()));
    }

    for (key, value) in options {
        if !ALLOWED_OPTION_KEYS.contains(&key.as_str()) {
            return Err(AppError::BadRequest(format!("不支持的头像选项: {key}")));
        }

        if key == "backgroundType" {
            let value = value
                .as_str()
                .ok_or_else(|| AppError::BadRequest("背景类型格式错误".to_string()))?;
            if !matches!(value, "solid" | "gradientLinear") {
                return Err(AppError::BadRequest("不支持的背景类型".to_string()));
            }
            continue;
        }

        let is_color = key.ends_with("Color");
        match value {
            Value::String(value) => validate_option_value(value, is_color)?,
            Value::Array(values) => {
                if values.is_empty() || values.len() > MAX_OPTION_VALUES {
                    return Err(AppError::BadRequest(format!("头像选项 {key} 数量超出范围")));
                }
                for value in values {
                    let value = value
                        .as_str()
                        .ok_or_else(|| AppError::BadRequest(format!("头像选项 {key} 格式错误")))?;
                    validate_option_value(value, is_color)?;
                }
            }
            _ => {
                return Err(AppError::BadRequest(format!(
                    "头像选项 {key} 必须是字符串或字符串数组"
                )));
            }
        }
    }

    let bytes = serde_json::to_vec(options)?;
    if bytes.len() > MAX_OPTIONS_BYTES {
        return Err(AppError::BadRequest("头像选项体积过大".to_string()));
    }

    Ok(())
}

/// 校验单个选项值。
fn validate_option_value(value: &str, is_color: bool) -> Result<(), AppError> {
    if value.is_empty() || value.chars().count() > MAX_OPTION_VALUE_LEN {
        return Err(AppError::BadRequest("头像选项值长度超出范围".to_string()));
    }

    if is_color {
        let length = value.len();
        if !matches!(length, 3 | 4 | 6 | 8) || !value.chars().all(|char| char.is_ascii_hexdigit()) {
            return Err(AppError::BadRequest("头像颜色必须是十六进制".to_string()));
        }
        return Ok(());
    }

    if !value
        .chars()
        .all(|char| char.is_ascii_alphanumeric() || char == '-' || char == '_')
    {
        return Err(AppError::BadRequest("头像选项值包含非法字符".to_string()));
    }

    Ok(())
}

/// 校验并解析图片 data URL。
pub(crate) fn parse_image_data_url(data_url: &str) -> Result<UploadedAvatar, AppError> {
    if data_url.len() > MAX_DATA_URL_LEN {
        return Err(AppError::BadRequest("图片过大".to_string()));
    }

    let (prefix, encoded) = IMAGE_PREFIXES
        .iter()
        .find_map(|prefix| data_url.strip_prefix(prefix).map(|rest| (*prefix, rest)))
        .ok_or_else(|| AppError::BadRequest("图片仅支持 WebP、PNG 或 JPEG".to_string()))?;

    let bytes = STANDARD
        .decode(encoded)
        .map_err(|_| AppError::BadRequest("图片编码无效".to_string()))?;
    if bytes.is_empty() {
        return Err(AppError::BadRequest("图片为空".to_string()));
    }

    let mime = prefix
        .trim_start_matches("data:")
        .trim_end_matches(";base64,")
        .to_string();

    Ok(UploadedAvatar {
        mime,
        data: encoded.to_string(),
    })
}

/// 上传头像持久化模型。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvatarImage {
    /// 主键，与用户 ID 相同。
    #[serde(rename = "_id")]
    pub id: String,
    /// MIME 类型。
    pub mime: String,
    /// Base64 图片数据。
    pub data: String,
    /// 更新时间，RFC3339。
    pub updated_at: String,
}

impl AvatarImage {
    /// 转换为数据库文档。
    pub fn to_document(&self) -> Result<nodblite::Document, AppError> {
        let value = serde_json::to_value(self)?;
        Ok(nodblite::Document::from_value(value)?)
    }

    /// 从数据库文档转换。
    pub fn from_document(map: Map<String, Value>) -> Result<Self, AppError> {
        Ok(serde_json::from_value(Value::Object(map))?)
    }
}
