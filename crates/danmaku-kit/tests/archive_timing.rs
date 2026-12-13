//! 归档准入与时间来源的集成测试。
//!
//! 验证「只收服务端时间」这条规则在真实 payload 上的行为，特别是
//! `PREPARING` 缺 `send_time` 时如何标注、以及最终如何借用邻近时间。

use danmaku_kit::archive::{is_server_timed, is_snapshot};
use danmaku_kit::protocol::parse_timed_events;
use danmaku_kit::time::{borrow_time, TimeSource};
use serde_json::json;

#[test]
fn danmaku_keeps_server_time() {
    let command = json!({
        "cmd": "DANMU_MSG",
        "info": [
            [0, 1, 25, 16_777_215, 1_800_000_061_234i64, -1312973962, 0, "", 0, 0, 0, "", 0, "{}", "{}", {}],
            "正文",
            [42, "观众", "", 0, 0, 0, 0, 0, 0],
        ],
    });
    let events = parse_timed_events(&command, 100);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event.event_type, "danmaku");
    assert_eq!(events[0].source, TimeSource::Server);
    assert_eq!(events[0].event.timestamp, 1_800_000_061);
}

#[test]
fn preparing_with_send_time_is_server_sourced() {
    let command = json!({
        "cmd": "PREPARING",
        "roomid": "1899237171",
        "round": 0,
        "send_time": 1_739_985_402_716i64
    });
    let events = parse_timed_events(&command, 1_899_237_171);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event.event_type, "preparing");
    assert_eq!(events[0].source, TimeSource::Server);
    assert_eq!(events[0].event.timestamp, 1_739_985_402);
}

#[test]
fn preparing_without_send_time_is_local_fallback() {
    let command = json!({"cmd": "PREPARING", "roomid": 999});
    let events = parse_timed_events(&command, 999);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].source, TimeSource::LocalFallback);
    assert!(!is_archive_ready(&events), "缺时间时不应直接入库");
}

#[test]
fn borrowed_time_makes_preparing_archivable() {
    let command = json!({"cmd": "PREPARING", "roomid": 999});
    let mut events = parse_timed_events(&command, 999);
    // 上一条服务端事件是 2026-12-12 某刻
    borrow_time(&mut events, Some(1_797_080_000));
    assert_eq!(events[0].event.timestamp, 1_797_080_000);
    assert_eq!(events[0].source, TimeSource::Borrowed);
    assert_eq!(events[0].event.event_type, "preparing");
}

#[test]
fn cutoff_v2_uses_server_timestamp() {
    let command = json!({
        "cmd": "CUT_OFF_V2",
        "data": {
            "cut_off_scene": 1,
            "timestamp": 1_731_590_280i64,
            "cut_off_data": {
                "cut_off_title": "违规提示",
                "cut_off_message_list": [
                    {"type": 1, "label": "处罚结果", "content": "切断本场直播"},
                    {"type": 1, "label": "违规原因", "content": "存在挂机行为"}
                ]
            }
        }
    });
    let events = parse_timed_events(&command, 100);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event.event_type, "liveCutoff");
    assert_eq!(events[0].source, TimeSource::Server);
    assert_eq!(events[0].event.timestamp, 1_731_590_280);
    assert_eq!(events[0].event.content, "存在挂机行为");
}

#[test]
fn events_without_server_time_are_not_returned() {
    // 在线人数、点赞数、警告、标题变更都不该出现在归档流里。
    for (cmd, payload) in [
        (
            "ONLINE_RANK_COUNT",
            json!({"data": {"count": 10, "online_count": 20}}),
        ),
        ("LIKE_INFO_V3_UPDATE", json!({"data": {"click_count": 300}})),
        ("WATCHED_CHANGE", json!({"data": {"num": 4000}})),
        ("WARNING", json!({"msg": "警告", "roomid": 1})),
        (
            "ROOM_CHANGE",
            json!({"data": {"title": "新标题", "area_id": 1}}),
        ),
    ] {
        let mut body = payload;
        body["cmd"] = json!(cmd);
        let events = parse_timed_events(&body, 1);
        assert!(events.is_empty(), "{cmd} 不应进入归档流");
    }
}

#[test]
fn snapshot_events_are_classified_separately() {
    for event_type in ["watched", "likes", "online"] {
        assert!(is_snapshot(event_type), "{event_type}");
        assert!(!is_server_timed(event_type), "{event_type}");
    }
}

fn is_archive_ready(events: &[danmaku_kit::time::TimedEvent]) -> bool {
    events.iter().all(|timed| timed.source.is_archivable())
}
