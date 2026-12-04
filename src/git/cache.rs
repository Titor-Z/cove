//! 只读浏览结果的进程内缓存。
//!
//! 键包含仓库路径、解析后的提交 ID 与请求参数。内容按提交寻址，
//! 推送产生新提交后不会命中旧结果，因此无需主动失效。

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};

/// 缓存条目上限，超出后按写入顺序淘汰最早的条目。
const MAX_ENTRIES: usize = 512;

/// 缓存内部状态。
struct Store {
    /// 键到结果 JSON 的映射。
    entries: HashMap<String, String>,
    /// 写入顺序，用于淘汰。
    order: VecDeque<String>,
}

/// 全局缓存实例。
static STORE: OnceLock<Mutex<Store>> = OnceLock::new();

/// 组合缓存键，各段以不可见分隔符连接，避免前缀相同导致的误命中。
pub fn key(parts: &[&str]) -> String {
    parts.join("\u{1f}")
}

/// 读取缓存内容。
pub fn get(cache_key: &str) -> Option<String> {
    let store = STORE.get_or_init(|| {
        Mutex::new(Store {
            entries: HashMap::new(),
            order: VecDeque::new(),
        })
    });
    let store = store.lock().ok()?;
    store.entries.get(cache_key).cloned()
}

/// 写入缓存内容。
pub fn put(cache_key: &str, value: String) {
    let store = STORE.get_or_init(|| {
        Mutex::new(Store {
            entries: HashMap::new(),
            order: VecDeque::new(),
        })
    });
    let Ok(mut store) = store.lock() else { return };

    if !store.entries.contains_key(cache_key) {
        store.order.push_back(cache_key.to_string());
    }
    store.entries.insert(cache_key.to_string(), value);

    while store.order.len() > MAX_ENTRIES {
        match store.order.pop_front() {
            Some(oldest) => store.entries.remove(&oldest),
            None => break,
        };
    }
}
