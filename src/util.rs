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
