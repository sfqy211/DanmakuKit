//! B 站接口响应模型。
//!
//! 从 DeskRadio 的 `src-tauri/src/models/` 抽取，保持原有 Serde 契约。
//! 全部为纯数据结构和轻量方法，不依赖任何运行时或平台能力。
//!
//! 不含 `settings`：那是客户端配置模型，依赖 Tauri 的 locale；
//! `message` 请直接用 [`crate::message`]。

pub mod account;
pub mod gift;
pub mod response;
pub mod room;
pub mod stream;
pub mod video;
