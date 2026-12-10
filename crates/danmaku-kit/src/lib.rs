//! 桌面应用与服务端共享的弹幕核心库。
//!
//! [`message`] 定义事件的 Serde 契约，[`protocol`] 提供 Bilibili 二进制封包、
//! 解包和命令解析，[`live`] 提供直播流与关键帧快照的纯解析，
//! [`util`] 提供匿名 uid、URL、时长等共享规则，
//! [`reference`] 提供上游 LAPLACE Chat SDK 事件字典的只读查询，用于校准解析覆盖。
//! 消息时间统一为 Unix 秒，连接管理和事件分发由调用方负责。

pub mod events;
pub mod live;
pub mod message;
mod pb;
pub mod protocol;
pub mod reference;
pub mod util;

pub use live::{LiveStreamInfo, LiveStreamUrlInfo, RoomKeyframeInfo};
pub use message::{DanmakuEvent, EventExtra, Medal};
pub use util::{generate_anon_uid, is_anon_uid, resolve_uid};
