//! 桌面应用与服务端共享的弹幕核心库。
//!
//! [`message`] 定义事件的 Serde 契约，[`protocol`] 提供 Bilibili 二进制封包、
//! 解包和命令解析，[`live`] 提供直播流与关键帧快照的纯解析，
//! [`util`] 提供匿名 uid、URL、时长等共享规则，
//! [`reference`] 提供上游 LAPLACE Chat SDK 事件字典的只读查询，用于校准解析覆盖。
//!
//! 面向 B 站接入的通用能力：
//! - [`bili`]：Cookie 凭据、WBI 签名、buvid 生成
//! - [`models`]：B 站接口响应模型
//! - [`live_context`]：直播间滚动上下文缓冲
//! - [`emoticon`]：表情元信息与纯表情判定
//! - [`flv_demux`]：FLV 解封装取 AAC 帧
//! - [`timeline`]：时间单位归一化、覆盖区间与缺口计算
//! - [`identity`]：事件消息 ID、指纹生成与去重
//!
//! 消息时间：`DanmakuEvent::timestamp` 统一为 Unix 秒；跨端传输（录制覆盖、
//! 归档事件）统一为 Unix 毫秒，用 [`timeline::to_unix_millis`] 转换。
//! 连接管理和事件分发由调用方负责。

pub mod archive;
pub mod bili;
pub mod emoticon;
pub mod events;
pub mod flv_demux;
pub mod identity;
pub mod live;
pub mod live_context;
pub mod message;
pub mod models;
mod pb;
pub mod protocol;
pub mod reference;
#[cfg(feature = "stream-proxy")]
pub mod stream_proxy;
pub mod time;
pub mod timeline;
pub mod util;

pub use archive::{is_server_timed, is_snapshot, SERVER_TIMED_EVENTS, SNAPSHOT_EVENTS};
pub use identity::{message_id, DedupEntry, DedupOutcome, DedupWindow};
pub use live::{LiveStreamInfo, LiveStreamUrlInfo, RoomKeyframeInfo};
pub use live_context::{LiveContext, TranscriptEntry};
pub use message::{DanmakuEvent, EventExtra, Medal};
pub use time::{borrow_time, TimeSource, TimedEvent};
pub use timeline::{
    covered_millis, gaps_in_window, merge_intervals, secs_to_millis, to_unix_millis,
    CoverageTracker, Interval,
};
pub use util::{generate_anon_uid, is_anon_uid, normalize_media_url, resolve_uid};
