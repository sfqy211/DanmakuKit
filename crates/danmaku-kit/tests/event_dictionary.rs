//! 事件字典的漂移保护。
//!
//! 解析器新增一个 `event_type` 却忘了登记到字典时，这里会失败；
//! 反过来，字典里的映射指向了不存在的本地类型时，这里也会失败。
//! 断言直接从源码文本提取，不需要为每条命令准备测试样本。

use danmaku_kit::reference::{
    event, event_type_of, events_for_command, implemented_events, unimplemented_events,
};
use std::collections::BTreeSet;

/// 解析器所在的源文件。新增解析器模块时同步加到这里。
const PARSER_SOURCES: [&str; 2] = [
    include_str!("../src/protocol.rs"),
    include_str!("../src/events.rs"),
];

/// 从解析器源码里提取所有会被下发到前端的 `type` 取值。
fn emitted_event_types() -> BTreeSet<String> {
    let mut types = BTreeSet::new();

    for source in PARSER_SOURCES {
        for line in source.lines() {
            let line = line.trim();

            // 字面量：event_type: "xxx".to_string()
            if let Some(rest) = line.strip_prefix("event_type:") {
                if let Some(text) = first_quoted(rest) {
                    types.insert(text);
                }
                continue;
            }

            // 动态调用：parse_live_status(command, room_id, "live", ...)
            if line.starts_with("return parse_live_status(") {
                if let Some(idx) = line.find("room_id, ") {
                    if let Some(text) = first_quoted(&line[idx + "room_id, ".len()..]) {
                        types.insert(text);
                    }
                }
            }
        }

        // 扩展解析器：`= base("eventType", …)`。字符串通常写在下一行，
        // 因此在整段源码上定位调用点，跳过空白后取首个字符串字面量。
        // 函数定义 `fn base(` 与其它地方的 `base(` 不会被 `= base(` 匹配到。
        for (index, _) in source.match_indices("= base(") {
            let rest = &source[index + "= base(".len()..];
            if let Some(text) = first_quoted(rest) {
                types.insert(text);
            }
        }

        // 通过参数传入事件的辅助函数：parse_room_mute(…, "roomMuteOn")、
        // parse_mod_change(…, "modAssign")、parse_simple_room_message(…, "liveWarning", …)。
        for marker in [
            "parse_room_mute(command, room_id, ",
            "parse_mod_change(command, room_id, ",
            "parse_simple_room_message(command, room_id, ",
        ] {
            for (index, _) in source.match_indices(marker) {
                let rest = &source[index + marker.len()..];
                if let Some(end) = rest.find('"') {
                    let tail = &rest[end + 1..];
                    if let Some(close) = tail.find('"') {
                        types.insert(tail[..close].to_string());
                    }
                }
            }
        }
    }

    // 去掉 format!/字符串模板里被误抓的片段
    types.retain(|text| !text.contains('{'));

    types
}

fn first_quoted(text: &str) -> Option<String> {
    let start = text.find('"')?;
    let rest = &text[start + 1..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

#[test]
fn every_emitted_type_is_registered_in_the_dictionary() {
    let emitted = emitted_event_types();
    assert!(
        emitted.len() >= 30,
        "解析器源码扫描不完整，只找到 {} 个 type：{emitted:?}",
        emitted.len()
    );

    let known: BTreeSet<String> = implemented_events()
        .iter()
        .filter_map(|name| event_type_of(name))
        .collect();

    let unregistered: Vec<&String> = emitted.difference(&known).collect();
    assert!(
        unregistered.is_empty(),
        "以下 type 会被下发但字典里没有登记：{unregistered:?}。\
         请更新 scripts/build-event-dictionary.mjs 的 danmakuKitMapping 后重新生成。"
    );
}

#[test]
fn dictionary_mappings_point_at_types_the_code_actually_emits() {
    let emitted = emitted_event_types();
    for name in implemented_events() {
        let mapped = event_type_of(&name).expect("implemented event should carry a mapping");
        assert!(
            emitted.contains(&mapped),
            "字典把 {name} 映射到 `{mapped}`，但解析器不会产出这个值（实际产出 {emitted:?}）"
        );
    }
}

#[test]
fn key_commands_resolve_to_the_expected_contracts() {
    let send_gift = events_for_command("SEND_GIFT");
    assert_eq!(
        send_gift.first().map(|event| event.name.as_str()),
        Some("Gift")
    );

    let danmu = events_for_command("DANMU_MSG");
    let message = danmu
        .iter()
        .find(|event| event.name == "Message")
        .expect("DANMU_MSG 应解析为 Message");
    assert_eq!(message.event_type.as_deref(), Some("message"));
    assert_eq!(message.danmaku_kit_type.as_deref(), Some("danmaku"));
    assert!(message.fields.iter().any(|field| field == "isMirror"));

    // V2 变体与开放平台变体都要能查到
    let gift_commands = &events_for_command("SEND_GIFT_V2")[0].commands;
    assert!(gift_commands.iter().any(|cmd| cmd == "SEND_GIFT_V2"));

    let super_chat = event("SuperChat").expect("SuperChat 契约缺失");
    assert_eq!(super_chat.event_type.as_deref(), Some("superchat"));
    assert_eq!(super_chat.danmaku_kit_type.as_deref(), Some("superChat"));
}

/// 参考仓库里所有可实现的命令都应已完成移植；剩下没实现的只能是上游内部类型。
#[test]
fn upstream_event_coverage_is_complete() {
    let missing = unimplemented_events();
    assert!(
        missing.is_empty(),
        "仍有未移植的上游事件：{missing:?}。若确认是内部容器类型，请加入 build-event-dictionary.mjs 的 intentionallyUnmapped。"
    );

    // 内部容器类型不参与解析，但必须留在字典里可查
    let internal = danmaku_kit::reference::event_dictionary()
        .get("danmakuKit")
        .and_then(|value| value.get("internal"))
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();
    assert!(
        internal.iter().any(|name| name == "OnlineRankV3"),
        "内部类型清单丢失"
    );
}

/// 每条已实现事件都必须能通过它的命令找到。
#[test]
fn implemented_events_are_reachable_from_their_commands() {
    for name in implemented_events() {
        let reference = event(&name).expect("已实现事件必须在字典中");
        if reference.commands.is_empty() {
            // System / Mvp 之类由调用方直接构造的命令，跳过命令查找
            continue;
        }
        let command = &reference.commands[0];
        assert!(
            !events_for_command(command).is_empty(),
            "{name} 的原始命令 `{command}` 无法在字典中反查"
        );
    }
}
