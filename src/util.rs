//! 通用时间工具。

use chrono::{DateTime, Duration, Utc};

/// 返回当前 UTC 时间的 RFC3339 字符串。
pub fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

/// 返回当前时间加上指定天数后的 RFC3339 字符串。
pub fn now_plus_days_rfc3339(days: i64) -> String {
    (Utc::now() + Duration::days(days)).to_rfc3339()
}

/// 归一化邮箱：去除首尾空白并转小写。
///
/// 提交作者邮箱与账号绑定邮箱统一走该函数，避免大小写差异导致无法关联。
pub fn normalize_email(email: &str) -> String {
    email.trim().to_ascii_lowercase()
}

/// 判断邮箱是否具备基本的 `本地名@域名` 结构。
///
/// 仅拦截明显非法输入，真实可达性交由邮件服务验证。
pub fn is_valid_email(email: &str) -> bool {
    if email.is_empty() || email.len() > 254 || email.contains(char::is_whitespace) {
        return false;
    }

    match email.split_once('@') {
        Some((local, domain)) => {
            !local.is_empty()
                && !domain.is_empty()
                && !domain.contains('@')
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
        }
        None => false,
    }
}

/// 判断 RFC3339 时间字符串是否已过期。
///
/// 无法解析的时间视为已过期，避免无效会话长期有效。
pub fn is_expired(rfc3339: &str) -> bool {
    DateTime::parse_from_rfc3339(rfc3339)
        .map(|time| time.with_timezone(&Utc) <= Utc::now())
        .unwrap_or(true)
}

/// 将 Unix 秒级时间戳转换为 RFC3339 字符串。
///
/// 时间戳非法时返回空字符串，调用方无需处理额外错误。
pub fn timestamp_to_rfc3339(seconds: i64) -> String {
    DateTime::<Utc>::from_timestamp(seconds, 0)
        .map(|time| time.to_rfc3339())
        .unwrap_or_default()
}
