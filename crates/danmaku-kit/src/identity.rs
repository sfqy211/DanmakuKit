//! 事件标识与去重契约。
//!
//! 从 LiveLoom Recorder 的 `capture.rs` 抽出。多节点录制同一场次时，同一个 B 站
//! 消息必须得到完全相同的 `message_id`，否则云端合并会认为是两条不同消息。
//!
//! ## 规则
//!
//! 1. **优先用 B 站原生 ID**（`DANMU_MSG` 的 `extra.id_str`）。合规字符直接内嵌，
//!    过长或含特殊字符时取 SHA-256 前缀。
//! 2. **没有原生 ID 时生成指纹**：`(schema, room_id, event_ts_ms, author, text)` 的
//!    SHA-256。作者字段只参与摘要，不随事件外传。
//! 3. **同一 `message_id` 出现不同内容即冲突**，调用方应拒绝整批而不是覆盖。

use sha2::{Digest, Sha256};

/// 指纹 schema 版本。字段顺序或参与字段变化时必须升版本，
/// 否则同一场次里新旧节点生成的指纹会不一致。
pub const FINGERPRINT_SCHEMA: &str = "danmaku-v1";

/// 原生 ID 允许直接内嵌的最大长度。
const MAX_INLINE_ID_LEN: usize = 96;

/// 去重结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DedupOutcome {
    /// 首次出现，应当保留。
    New,
    /// 已存在且内容相同，应丢弃。
    Duplicate,
    /// 已存在但内容不同，属于冲突，调用方应拒绝整批。
    Conflict,
}

/// 事件的可比较内容。只有这些字段参与「相同」判定。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DedupEntry {
    pub message_id: String,
    /// 事件类型（`danmaku` / `subtitle` 等），参与比较。
    pub kind: String,
    /// 事件时间（Unix 毫秒）。
    pub event_ts_ms: i64,
    pub text: String,
}

/// 累积去重表。窗口有界，避免长场次内存无限增长。
pub struct DedupWindow {
    entries: std::collections::HashMap<String, DedupEntry>,
    order: std::collections::VecDeque<String>,
    capacity: usize,
}

impl Default for DedupWindow {
    fn default() -> Self {
        Self::with_capacity(4096)
    }
}

impl DedupWindow {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            entries: std::collections::HashMap::with_capacity(capacity),
            order: std::collections::VecDeque::with_capacity(capacity),
            capacity: capacity.max(1),
        }
    }

    /// 放入一条事件并返回去重结论。
    ///
    /// 首次出现时记录并返回 [`DedupOutcome::New`]；超出容量时按到达顺序淘汰最早的条目。
    pub fn insert(&mut self, entry: DedupEntry) -> DedupOutcome {
        if let Some(existing) = self.entries.get(&entry.message_id) {
            return if existing == &entry {
                DedupOutcome::Duplicate
            } else {
                DedupOutcome::Conflict
            };
        }

        self.order.push_back(entry.message_id.clone());
        self.entries.insert(entry.message_id.clone(), entry);

        while self.order.len() > self.capacity {
            if let Some(evicted) = self.order.pop_front() {
                self.entries.remove(&evicted);
            }
        }
        DedupOutcome::New
    }

    /// 已记录条目数量。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 清空（切换场次时调用）。
    pub fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
    }
}

/// 生成消息 ID。
///
/// - 有原生 ID 且格式合规、长度 `<= 96`：`dm:<原生ID>`
/// - 有原生 ID 但过长或含特殊字符：`dm-h:<sha256 前 16 字节 hex>`
/// - 无原生 ID：`fp:<sha256 前 16 字节 hex>`
pub fn message_id(
    native_id: Option<&str>,
    room_id: &str,
    event_ts_ms: i64,
    author_id: u64,
    text: &str,
) -> String {
    match native_id.filter(|value| !value.is_empty() && *value != "0") {
        Some(id) if is_inline_safe(id) => format!("dm:{id}"),
        Some(id) => format!("dm-h:{}", short_hash(id.as_bytes())),
        None => format!(
            "fp:{}",
            short_hash(&fingerprint_payload(room_id, event_ts_ms, author_id, text))
        ),
    }
}

/// 原生 ID 是否可以直接内嵌（ASCII 字母数字与 `_ - . :`，长度不超过 96）。
pub fn is_inline_safe(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_INLINE_ID_LEN
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_-.:".contains(&byte))
}

/// 指纹原文。字段用 JSON 数组序列化，避免分隔符歧义。
///
/// 作者 ID 只进摘要，不随消息外传。
pub fn fingerprint_payload(
    room_id: &str,
    event_ts_ms: i64,
    author_id: u64,
    text: &str,
) -> Vec<u8> {
    serde_json::to_vec(&(FINGERPRINT_SCHEMA, room_id, event_ts_ms, author_id, text))
        .unwrap_or_default()
}

/// SHA-256 前 16 字节的小写 hex（32 字符）。
fn short_hash(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest[..16]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_safe_native_id_is_embedded() {
        assert_eq!(
            message_id(Some("12345"), "7", 1_723_979_200_000, 42, "hi"),
            "dm:12345"
        );
    }

    #[test]
    fn unsafe_native_id_is_hashed() {
        let id = "x".repeat(200);
        let message_id = message_id(Some(&id), "7", 1_723_979_200_000, 42, "hi");
        assert!(message_id.starts_with("dm-h:"));
        assert_eq!(message_id.len(), "dm-h:".len() + 32);
    }

    #[test]
    fn zero_and_empty_native_ids_fall_back_to_fingerprint() {
        for native in [None, Some(""), Some("0")] {
            let message_id = message_id(native, "7", 1_723_979_200_000, 42, "hi");
            assert!(message_id.starts_with("fp:"), "{message_id}");
        }
    }

    #[test]
    fn fingerprint_is_stable_and_field_sensitive() {
        let base = message_id(None, "7", 1_723_979_200_000, 42, "hi");
        assert_eq!(base, message_id(None, "7", 1_723_979_200_000, 42, "hi"));
        // 任一分量变化都应得到不同指纹
        assert_ne!(base, message_id(None, "8", 1_723_979_200_000, 42, "hi"));
        assert_ne!(base, message_id(None, "7", 1_723_979_200_001, 42, "hi"));
        assert_ne!(base, message_id(None, "7", 1_723_979_200_000, 43, "hi"));
        assert_ne!(base, message_id(None, "7", 1_723_979_200_000, 42, "hi!"));
    }

    #[test]
    fn fingerprint_avoids_delimiter_collisions() {
        // 若用字符串拼接，"ab"+"c" 与 "a"+"bc" 会撞；JSON 数组不会
        assert_ne!(
            message_id(None, "a", 1_700_000_000_000, 1, "bc"),
            message_id(None, "ab", 1_700_000_000_000, 1, "c")
        );
    }

    #[test]
    fn inline_safety_rules() {
        assert!(is_inline_safe("abc-123_.:"));
        assert!(!is_inline_safe(""));
        assert!(!is_inline_safe("含有中文"));
        assert!(!is_inline_safe(&"x".repeat(97)));
    }

    #[test]
    fn dedup_window_reports_new_duplicate_and_conflict() {
        let mut window = DedupWindow::with_capacity(8);
        let entry = DedupEntry {
            message_id: "dm:1".into(),
            kind: "danmaku".into(),
            event_ts_ms: 1_700_000_000_000,
            text: "hi".into(),
        };
        assert_eq!(window.insert(entry.clone()), DedupOutcome::New);
        assert_eq!(window.insert(entry.clone()), DedupOutcome::Duplicate);

        let mut conflict = entry.clone();
        conflict.text = "changed".into();
        assert_eq!(window.insert(conflict), DedupOutcome::Conflict);
        assert_eq!(window.len(), 1);
    }

    #[test]
    fn dedup_window_evicts_oldest() {
        let mut window = DedupWindow::with_capacity(2);
        for id in ["a", "b", "c"] {
            window.insert(DedupEntry {
                message_id: id.into(),
                kind: "danmaku".into(),
                event_ts_ms: 0,
                text: "t".into(),
            });
        }
        assert_eq!(window.len(), 2);
        // "a" 已被淘汰，再次插入视为新事件
        assert_eq!(
            window.insert(DedupEntry {
                message_id: "a".into(),
                kind: "danmaku".into(),
                event_ts_ms: 0,
                text: "t".into(),
            }),
            DedupOutcome::New
        );
    }

    #[test]
    fn dedup_window_clear_resets_state() {
        let mut window = DedupWindow::default();
        window.insert(DedupEntry {
            message_id: "a".into(),
            kind: "danmaku".into(),
            event_ts_ms: 0,
            text: "t".into(),
        });
        window.clear();
        assert!(window.is_empty());
    }
}
