//! 上游 LAPLACE Chat SDK 事件字典的只读访问。
//!
//! 字典由 `scripts/build-event-dictionary.mjs` 从
//! `docs/reference/laplace-event-types.md` 生成，只描述契约，不参与解析。
//! 用途是把上游的标准化事件当"字典项"，校准本 crate 自己的解析覆盖：
//! 哪些命令已实现、对应哪个本地 `type`、还有哪些没做。
//!
//! ## 示例
//!
//! ```no_run
//! use danmaku_kit::reference::{event_type_of, events_for_command, unimplemented_events};
//!
//! assert_eq!(event_type_of("Gift").as_deref(), Some("gift"));
//! let gift = events_for_command("SEND_GIFT");
//! assert_eq!(gift[0].name, "Gift");
//! assert!(unimplemented_events().iter().any(|name| name == "SuperChatDelete"));
//! ```

use serde_json::Value;
use std::sync::OnceLock;

/// 随 crate 打包的字典原文（JSON）。
pub const LAPLACE_EVENTS_JSON: &str = include_str!("../data/laplace-events.json");

static DICTIONARY: OnceLock<Value> = OnceLock::new();

/// 上游字典的完整 JSON 值。首次调用时解析并缓存。
pub fn event_dictionary() -> &'static Value {
    DICTIONARY.get_or_init(|| {
        serde_json::from_str(LAPLACE_EVENTS_JSON).expect("laplace-events.json 必须是合法 JSON")
    })
}

/// 字典中的一条事件契约。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventReference {
    /// LAPLACE 事件名，例如 `Gift`、`SuperChatDelete`。
    pub name: String,
    /// 标准化事件的 `type` 判别值，例如 `gift`、`superchat-delete`。
    pub event_type: Option<String>,
    /// 对应的 B 站原始 cmd，例如 `SEND_GIFT`、`SEND_GIFT_V2`。
    pub commands: Vec<String>,
    /// 已在 `danmaku-kit` 中实现时，对应的本地 `DanmakuEvent::event_type` 取值。
    pub danmaku_kit_type: Option<String>,
    /// 字段名列表（不含类型细节）。
    pub fields: Vec<String>,
}

fn read_events() -> &'static [Value] {
    event_dictionary()
        .get("events")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .expect("字典缺少 events 数组")
}

fn to_reference(event: &Value) -> EventReference {
    EventReference {
        name: event
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        event_type: event
            .get("type")
            .and_then(Value::as_str)
            .map(str::to_string),
        commands: event
            .get("commands")
            .and_then(Value::as_array)
            .map(|commands| {
                commands
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        danmaku_kit_type: event
            .get("danmakuKit")
            .and_then(Value::as_str)
            .map(str::to_string),
        fields: event
            .get("fields")
            .and_then(Value::as_array)
            .map(|fields| {
                fields
                    .iter()
                    .filter_map(|field| field.get("name").and_then(Value::as_str))
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
    }
}

/// 全部事件契约。
pub fn events() -> Vec<EventReference> {
    read_events().iter().map(to_reference).collect()
}

/// 按 LAPLACE 事件名查找，例如 `Message`、`Gift`。
pub fn event(name: &str) -> Option<EventReference> {
    read_events()
        .iter()
        .find(|event| event.get("name").and_then(Value::as_str) == Some(name))
        .map(to_reference)
}

/// 按 B 站原始 cmd 查找。一个 cmd 可能对应多条事件契约（例如 V2 变体）。
pub fn events_for_command(command: &str) -> Vec<EventReference> {
    read_events()
        .iter()
        .filter(|event| {
            event
                .get("commands")
                .and_then(Value::as_array)
                .is_some_and(|commands| commands.iter().any(|item| item.as_str() == Some(command)))
        })
        .map(to_reference)
        .collect()
}

/// 某个 LAPLACE 事件已实现时，返回本地 `DanmakuEvent::event_type` 取值。
pub fn event_type_of(name: &str) -> Option<String> {
    event(name).and_then(|event| event.danmaku_kit_type)
}

/// 已在 `danmaku-kit` 中实现的事件名。
pub fn implemented_events() -> Vec<String> {
    read_events()
        .iter()
        .filter(|event| {
            event
                .get("danmakuKit")
                .is_some_and(|value| !value.is_null())
        })
        .filter_map(|event| event.get("name").and_then(Value::as_str))
        .map(str::to_string)
        .collect()
}

/// 尚未实现的 LAPLACE 事件名（不含上游内部容器类型）。
pub fn unimplemented_events() -> Vec<String> {
    let internal: Vec<String> = internal_events();
    read_events()
        .iter()
        .filter(|event| event.get("danmakuKit").is_none_or(Value::is_null))
        .filter_map(|event| event.get("name").and_then(Value::as_str))
        .filter(|name| !internal.iter().any(|item| item == name))
        .map(str::to_string)
        .collect()
}

/// 不参与解析的上游内部容器类型（`OnlineRankV3` 等）。
pub fn internal_events() -> Vec<String> {
    event_dictionary()
        .get("danmakuKit")
        .and_then(|value| value.get("internal"))
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}
