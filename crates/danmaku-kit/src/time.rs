//! 事件时间的来源标注。
//!
//! 归档要求所有入库事件都带**服务端时间**：多节点采集同一条消息时，只有服务端
//! 下发的时刻才跨节点一致。本机时钟会因时区错误、NTP 未同步、时钟漂移而各自
//! 偏差几分钟，用它做去重和时间线会让同一事件在不同节点上得到不同时间。
//!
//! 因此解析结果显式带上 [`TimeSource`]，由调用方决定是否接受本机兜底：
//!
//! - 客户端展示（DeskRadio）：允许本机兜底，否则缺时间的消息会直接消失。
//! - 归档（Recorder → API）：只接受 [`TimeSource::Server`]。
//!
//! 「缺时间」有两类，处理方式不同：
//!
//! 1. **字段从上就没带时间**（如 `ONLINE_RANK_COUNT`、`LIKE_INFO_V3_UPDATE`）。
//!    这类事件的语义是「此刻房间状态」，本机收到的时刻就是它唯一的时刻。
//!    它们不进事件表，只在场次汇总里取最终快照。
//! 2. **时间字段本该存在但缺失**（如 `PREPARING` 没带 `send_time`）。
//!    这类事件必须入库（下播是场次边界），但可以用**邻近的服务端事件时间**
//!    借用过来——误差只取决于上一条事件距今多久，远小于本机时钟偏差。

/// 事件时间的来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeSource {
    /// B 站服务端下发的时间戳。跨节点一致，可用于归档、去重与游标分页。
    Server,
    /// 由调用方借用邻近的服务端事件时间补齐。
    ///
    /// 事件本身没带时间字段，但它落在某条服务端事件之后，
    /// 用那条事件的时间作为上界。精度取决于事件密度。
    Borrowed,
    /// 本机时钟兜底。**不可入库**：时区与时钟同步都不可控。
    LocalFallback,
}

impl TimeSource {
    /// 是否可用于归档。只有服务端时间够格。
    pub fn is_archivable(self) -> bool {
        matches!(self, TimeSource::Server)
    }

    /// 稳定字符串，用于落库与接口传输。
    pub fn as_str(self) -> &'static str {
        match self {
            TimeSource::Server => "server",
            TimeSource::Borrowed => "borrowed",
            TimeSource::LocalFallback => "local",
        }
    }
}

/// 带时间来源的事件。
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TimedEvent {
    pub event: crate::message::DanmakuEvent,
    pub source: TimeSource,
}

impl TimedEvent {
    pub fn server(event: crate::message::DanmakuEvent) -> Self {
        Self {
            event,
            source: TimeSource::Server,
        }
    }

    pub fn local(event: crate::message::DanmakuEvent) -> Self {
        Self {
            event,
            source: TimeSource::LocalFallback,
        }
    }
}

/// 给一批缺服务端时间的事件补时间。
///
/// 规则：用 `anchor`（当前已知的最近一条服务端事件时间，Unix 秒）作为这些事件的
/// 时间，来源标为 [`TimeSource::Borrowed`]。没有 anchor 时保持原样。
///
/// 这样在线人数快照等多节点数据能落在同一条服务端时间轴上，而不是各节点的本机时钟。
pub fn borrow_time(events: &mut [TimedEvent], anchor: Option<i64>) {
    let Some(anchor) = anchor.filter(|value| *value > 0) else {
        return;
    };
    for timed in events {
        if timed.source == TimeSource::LocalFallback {
            timed.event.timestamp = anchor as u64;
            timed.source = TimeSource::Borrowed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(timestamp: u64) -> crate::message::DanmakuEvent {
        serde_json::from_value(serde_json::json!({
            "id": "x", "roomId": 1, "type": "online", "username": "",
            "content": "", "timestamp": timestamp, "uid": 0, "color": 0,
            "guardLevel": 0, "isAdmin": false, "dmType": 0,
        }))
        .unwrap()
    }

    #[test]
    fn only_server_time_is_archivable() {
        assert!(TimeSource::Server.is_archivable());
        assert!(!TimeSource::Borrowed.is_archivable());
        assert!(!TimeSource::LocalFallback.is_archivable());
    }

    #[test]
    fn borrow_overrides_local_time() {
        let mut events = vec![TimedEvent::local(event(1))];
        borrow_time(&mut events, Some(1_800_000_000));
        assert_eq!(events[0].event.timestamp, 1_800_000_000);
        assert_eq!(events[0].source, TimeSource::Borrowed);
    }

    #[test]
    fn borrow_keeps_server_time() {
        let mut events = vec![TimedEvent::server(event(42))];
        borrow_time(&mut events, Some(1_800_000_000));
        assert_eq!(events[0].event.timestamp, 42);
        assert_eq!(events[0].source, TimeSource::Server);
    }

    #[test]
    fn borrow_without_anchor_is_a_noop() {
        let mut events = vec![TimedEvent::local(event(7))];
        borrow_time(&mut events, None);
        assert_eq!(events[0].event.timestamp, 7);
        assert_eq!(events[0].source, TimeSource::LocalFallback);
    }
}
