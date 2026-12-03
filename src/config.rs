//! 运行配置。
//!
//! 配置全部来自环境变量，保持单二进制部署的零配置文件目标。

use std::{env, net::SocketAddr, path::PathBuf};

use crate::error::AppError;

/// 会话 Cookie 名称。
pub const SESSION_COOKIE: &str = "forge_session";

/// 应用运行配置。
#[derive(Debug, Clone)]
pub struct Config {
    /// 数据根目录，保存数据库与裸仓库。
    pub data_dir: PathBuf,
    /// nodblite 数据库文件路径。
    pub database_path: PathBuf,
    /// 裸仓库根目录。
    pub git_root: PathBuf,
    /// HTTP 监听地址。
    pub bind_address: SocketAddr,
    /// SSH 监听地址，`None` 表示关闭 SSH 服务。
    pub ssh_bind: Option<SocketAddr>,
    /// SSH 主机私钥路径。
    pub ssh_host_key_path: PathBuf,
    /// 对外访问基地址，用于拼接 clone URL。
    pub base_url: String,
    /// SSH clone 基地址，例如 `ssh://git@example.com:2222`。
    pub ssh_url: Option<String>,
    /// 会话有效天数。
    pub session_days: i64,
}

impl Config {
    /// 从环境变量加载配置并填充默认值。
    pub fn from_env() -> Result<Self, AppError> {
        let data_dir = env::var("FORGE_DATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("data"));

        let database_path = data_dir.join("forge.nodb");
        let git_root = data_dir.join("git");

        let bind_raw = env::var("FORGE_BIND").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
        let bind_address = bind_raw.parse::<SocketAddr>().map_err(|error| {
            AppError::BadRequest(format!("FORGE_BIND 不是合法监听地址: {error}"))
        })?;

        let base_url =
            env::var("FORGE_BASE_URL").unwrap_or_else(|_| format!("http://{bind_address}"));

        let ssh_bind_raw =
            env::var("FORGE_SSH_BIND").unwrap_or_else(|_| "127.0.0.1:2222".to_string());
        let ssh_bind = if matches!(ssh_bind_raw.trim(), "" | "off" | "none" | "disable") {
            None
        } else {
            Some(ssh_bind_raw.parse::<SocketAddr>().map_err(|error| {
                AppError::BadRequest(format!("FORGE_SSH_BIND 不是合法监听地址: {error}"))
            })?)
        };

        let ssh_url = ssh_bind.map(|bind| {
            env::var("FORGE_SSH_URL").unwrap_or_else(|_| {
                let host = host_from_url(&base_url)
                    .map(|host| host.to_string())
                    .unwrap_or_else(|| bind.ip().to_string());
                let host = if host.contains(':') && !host.starts_with('[') {
                    format!("[{host}]")
                } else {
                    host
                };
                format!("ssh://git@{host}:{}", bind.port())
            })
        });

        let ssh_host_key_path = data_dir.join("ssh_host_ed25519_key");

        Ok(Self {
            data_dir,
            database_path,
            git_root,
            bind_address,
            ssh_bind,
            ssh_host_key_path,
            base_url,
            ssh_url,
            session_days: 30,
        })
    }

    /// 创建数据目录与裸仓库根目录。
    pub fn ensure_directories(&self) -> Result<(), AppError> {
        std::fs::create_dir_all(&self.data_dir)?;
        std::fs::create_dir_all(&self.git_root)?;
        Ok(())
    }
}

/// 从对外基地址中提取主机名，忽略端口与路径。
fn host_from_url(url: &str) -> Option<&str> {
    let rest = url.split_once("://").map(|(_, rest)| rest).unwrap_or(url);
    let authority = rest.split('/').next()?;
    let authority = authority.rsplit('@').next().unwrap_or(authority);

    if let Some(stripped) = authority.strip_prefix('[') {
        return stripped.split_once(']').map(|(host, _)| host);
    }

    Some(authority.split(':').next().unwrap_or(authority))
}
