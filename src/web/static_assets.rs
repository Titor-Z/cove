//! 静态资源与 SPA 回退。
//!
//! 使用 `rust-embed` 把前端构建产物编译进二进制，实现单文件部署。
//! 访问未知的前端路由时返回 `index.html`，由前端路由接管。

use axum::{
    http::{HeaderMap, StatusCode, Uri, header},
    response::{Html, IntoResponse, Response},
};
use rust_embed::RustEmbed;

use crate::error::AppError;

/// 内嵌的前端构建产物。
#[derive(RustEmbed)]
#[folder = "web/dist"]
struct WebAssets;

/// 处理静态资源与 SPA 回退。
pub async fn serve(uri: Uri, headers: HeaderMap) -> Response {
    let path = uri.path().trim_start_matches('/');
    if path.starts_with("api/") {
        return AppError::NotFound(format!("接口 /{path} 不存在")).into_response();
    }

    let requested = match path.is_empty() {
        true => "index.html",
        false => path,
    };

    if let Some(asset) = WebAssets::get(requested) {
        let mime = mime_guess::from_path(requested).first_or_octet_stream();
        return ([(header::CONTENT_TYPE, mime.as_ref())], asset.data).into_response();
    }

    // 浏览器地址栏导航时 Accept 包含 text/html，此时回退到 SPA 入口；
    // 脚本或样式请求缺少文件则返回 404，避免把 JS/CSS 错误地当成 HTML。
    let expects_html = headers
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.contains("text/html"));

    if !expects_html {
        return (StatusCode::NOT_FOUND, "资源不存在").into_response();
    }

    match WebAssets::get("index.html") {
        Some(index) => Html(index.data).into_response(),
        None => (
            StatusCode::SERVICE_UNAVAILABLE,
            "前端尚未构建，请先运行 web 构建脚本",
        )
            .into_response(),
    }
}
