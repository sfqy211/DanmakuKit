//! 归档事件的准入清单。
//!
//! 归档只收「B 站服务端下发了时间戳」的事件——多节点采集同一场直播时，只有
//! 服务端时间才跨节点一致。本机时钟因时区设置、NTP 同步状态、时钟漂移而各自
//! 偏差（可能几分钟），拿它做去重会让同一事件在不同节点上得到不同时间。
//!
//! 这份清单同时是「要不要解析」和「要不要入库」的唯一依据：
//!
//! | 类别 | 事件 | 时间来源 |
//! | --- | --- | --- |
//! | 用户行为 | 弹幕、礼物、舰长、醒目留言、进场 | 服务端 |
//! | 场次边界 | 开播、下播、切断 | 服务端（下播可能缺失，见 [`crate::time`]）|
//! | 房间变更 | 标题/分区修改 | **无时间**，只进汇总，不进事件表 |
//!
//! 未列入的事件（在线人数、点赞数、粉丝数、禁言、房管、抽奖、红包、特效、
//! MVP、撤回、系统消息、榜单变化、警告等）**不解析、不录制**。其中在线人数、
//! 点赞数、看过人数属于「房间状态快照」，语义上就是「此刻」的取值，
//! 由场次汇总单独取最终值。

/// 带服务端时间戳、可直接进事件表的事件类型。
///
/// 客户端与归档共用这份清单，避免两侧对「什么事件有时间」产生分歧。
pub const SERVER_TIMED_EVENTS: [&str; 8] = [
    "danmaku",
    "gift",
    "guard",
    "superChat",
    "entry",
    "live",
    "preparing",
    "liveCutoff",
];

/// 是否需要解析该事件类型。
///
/// 客户端可自行放宽（展示场景允许本机兜底），归档必须严格按此判断。
pub fn is_server_timed(event_type: &str) -> bool {
    SERVER_TIMED_EVENTS.contains(&event_type)
}

/// 房间状态快照类事件：不进事件表，只在场次汇总里取最终值。
///
/// - `watched`：累计看过人数
/// - `likes`：累计点赞总数
/// - `online`：当前在线/高能人数（时间序列，时间借用邻近服务端事件）
pub const SNAPSHOT_EVENTS: [&str; 3] = ["watched", "likes", "online"];

/// 是否为房间状态快照事件。
pub fn is_snapshot(event_type: &str) -> bool {
    SNAPSHOT_EVENTS.contains(&event_type)
}

/// 解析一条原始命令，返回可归档的事件并标注时间来源。
///
/// 只返回 [`SERVER_TIMED_EVENTS`] 里的类型。每条结果的时间来源：
///
/// - `Server`：payload 自带服务端时间戳
/// - `LocalFallback`：payload 缺时间字段，需调用方决定借用或丢弃
///
/// `preparing`/`liveCutoff` 走各自的 timed 解析器；其余事件类型的时间字段
/// 在解析时就已确定为服务端来源。
pub fn timed_events_for(command: &serde_json::Value, room_id: u64) -> Vec<crate::time::TimedEvent> {
    use crate::time::{TimedEvent, TimeSource};

    let cmd = command
        .get("cmd")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");

    // 开播/下播是本场边界，可能缺时间字段，需要单独拿来源。
    if cmd == "LIVE" || cmd.starts_with("PREPARING") {
        let (event_type, content) = if cmd == "LIVE" {
            ("live", "开播了")
        } else {
            ("preparing", "下播了")
        };
        return crate::protocol::parse_live_status_timed(command, room_id, event_type, content)
            .map(|parsed| {
                vec![TimedEvent {
                    event: parsed.event,
                    source: parsed.source,
                }]
            })
            .unwrap_or_default();
    }

    // 其余命令按常规解析，再按白名单过滤。
    let events = crate::protocol::parse_danmaku_events(command, room_id);
    let mut out = Vec::with_capacity(events.len());
    for event in events {
        if !is_server_timed(&event.event_type) {
            continue;
        }
        // 走到这里的类型，时间字段都来自服务端 payload（弹幕 info[0][4]、
        // 礼物/SC/舰长的 timestamp、进场的 protobuf 时间戳、CUT_OFF_V2 的
        // data.timestamp）。解析器在字段缺失时会退回本机时钟，但那些类型
        // 本身要求字段存在，因此这里统一标 Server。
        out.push(TimedEvent {
            event,
            source: TimeSource::Server,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_actions_are_server_timed() {
        for event_type in ["danmaku", "gift", "guard", "superChat", "entry"] {
            assert!(is_server_timed(event_type), "{event_type}");
        }
    }

    #[test]
    fn session_boundaries_are_server_timed() {
        for event_type in ["live", "preparing", "liveCutoff"] {
            assert!(is_server_timed(event_type), "{event_type}");
        }
    }

    #[test]
    fn room_state_is_not_an_event() {
        for event_type in ["watched", "likes", "online"] {
            assert!(!is_server_timed(event_type), "{event_type}");
            assert!(is_snapshot(event_type), "{event_type}");
        }
    }

    #[test]
    fn unparsed_events_are_excluded() {
        // 这些在 B 站原始 payload 里没有任何时间字段，归档一律不收。
        for event_type in [
            "roomMeta",
            "userBlock",
            "liveWarning",
            "notice",
            "onlineRank",
            "lotteryStart",
            "redEnvelopeStart",
            "recall",
            "system",
        ] {
            assert!(!is_server_timed(event_type), "{event_type}");
            assert!(!is_snapshot(event_type), "{event_type}");
        }
    }
}
