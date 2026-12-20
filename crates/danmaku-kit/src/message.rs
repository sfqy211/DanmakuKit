//! 事件 Serde 契约。
//!
//! [`DanmakuEvent`] 是所有命令解析后的统一事件；各命令特有的字段放在
//! [`EventExtra`] 里，通过 `#[serde(flatten)]` 平铺输出，未使用的字段不会
//! 出现在 JSON 中，因此新增事件类型不会改变既有消息的序列化结果。

use serde_json::Value;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Medal {
    pub name: String,
    pub level: u64,
    /// 是否点亮（1=点亮, 0=熄灭）
    pub is_light: u8,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DanmakuEvent {
    pub id: String,
    pub room_id: u64,
    #[serde(rename = "type")]
    pub event_type: String,
    pub username: String,
    pub content: String,
    /// 醒目留言译文（仅 SC 开启「同步翻译」时提供，来源 message_trans / message_jpn），未开启或无翻译时为空
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_trans: Option<String>,
    /// 消息时间，Unix **秒**。各命令原始下发单位不一致（DANMU_MSG 是毫秒，
    /// 礼物/SC/舰长是秒），解析时统一由 `to_unix_seconds` 归一化。
    pub timestamp: u64,
    pub avatar: Option<String>,
    pub medal: Option<Medal>,
    pub wealth_level: Option<u64>,
    pub uid: u64,
    pub color: u32,
    pub guard_level: u8,
    pub is_admin: bool,
    pub dm_type: u8,
    pub price: Option<u32>,
    pub gift_name: Option<String>,
    pub count: Option<u32>,
    pub background_color: Option<String>,
    pub background_bottom_color: Option<String>,
    pub background_price_color: Option<String>,
    pub message_font_color: Option<String>,
    pub background_image: Option<String>,
    pub emots: Option<Value>,
    pub emoticon_options: Option<Value>,
    /// @回复的目标用户 UID
    pub reply_uid: Option<u64>,
    /// @回复的目标用户名
    pub reply_username: Option<String>,
    /// 高能榜排名（仅前 3 名有值）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contribution_rank: Option<u8>,
    /// 弹幕气泡渐变背景色（`#RRGGBBAA,#RRGGBBAA,#RRGGBBAA`，起止/边框三档）。
    /// 随 `DANMU_MSG` 的 `info[0][11]` 一起下发；`info[0][10]` 是样式 ID（0 = 无气泡）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bubble_color: Option<String>,
    /// 各事件类型特有的字段，平铺到同一层 JSON。
    #[serde(flatten, default)]
    pub extra: EventExtra,
}

/// 事件专属字段。全部可选，未使用的字段不参与序列化。
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EventExtra {
    // ---- 弹幕补充（Message）----
    /// 弹幕唯一识别 id，用于举报与弹幕回复
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_str: Option<String>,
    /// 弹幕签名，配合 `idStr` 举报
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sign: Option<String>,
    /// 弹幕类型：0 普通，2 红包（自动弹幕）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_type: Option<u8>,
    /// 用户类型：0 普通，1 房管，100 主播
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_type: Option<u8>,
    /// 老版用户直播等级
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_lvl: Option<u32>,
    /// 是否为舰队指挥官
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guard_leader: Option<bool>,
    /// 是否跨房弹幕（`DANMU_MSG_MIRROR` 或 `extra.is_mirror`）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_mirror: Option<bool>,
    /// 用户名颜色（`#RRGGBB`，普通用户为空）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_color: Option<String>,
    /// b 豆表情包（`extra.emots`）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bmotes: Option<Value>,

    // ---- 礼物补充（Gift / Toast / Mvp）----
    /// `gold` 金瓜子（现金）/ `silver` 银瓜子（兑换）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coin_type: Option<String>,
    /// 礼物动作名称，例如「投喂」
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift_action: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift_icon: Option<String>,
    /// 当前用户包裹中剩余数量，0 可能代表非包裹礼物
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift_remain: Option<u32>,
    /// 礼物所处事务源：`Live` / `voice_chat_room`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_source: Option<String>,
    /// 礼物接收方（多人连麦时会与当前主播不同）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver: Option<Value>,
    /// 盲盒信息
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blind_gift: Option<Value>,
    /// 礼物特效时长（秒），由金额推导
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<u64>,

    // ---- 大航海（Toast）----
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toast_type: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toast_amount: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toast_amount_unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toast_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toast_total_count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toast_id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect_id: Option<u32>,

    // ---- 醒目留言（SuperChat / SuperChatDelete）----
    /// SC 是否已被删除
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sc_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sc_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sc_amount: Option<u32>,
    /// 被删除的 SC id 列表（`SUPER_CHAT_MESSAGE_DELETE`）
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sc_ids: Vec<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trans_mark: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_audited: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_frame: Option<String>,

    // ---- 交互 / 进场特效（Interaction / EntryEffect）----
    /// 交互行为：1 进场 2 关注 3 分享 4 特别关注 5 互相关注
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<u32>,
    /// MVP/特效动作文案（如「解锁」）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_text: Option<String>,
    /// 关注关系提示（`relation_tail`）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relation: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_animated: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_avatar: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_wealth_medal: Option<bool>,

    // ---- 弹幕撤回（RecallDanmaku）----
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recall_type: Option<u32>,
    /// 被撤回弹幕的原始 id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_id: Option<String>,

    // ---- 房间状态（RoomMetaUpdate / RoomNameUpdate / WatchedUpdate / OnlineUpdate）----
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fans: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fansclub: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_area: Option<String>,
    /// 二级分区 ID（`ROOM_CHANGE.area_id`）。名称可能重名，ID 不会。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area_id: Option<u64>,
    /// 一级分区 ID（`ROOM_CHANGE.parent_area_id`）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_area_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watched: Option<u64>,
    /// 在线观众数（`ONLINE_RANK_COUNT.online_count`）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub online: Option<u64>,
    /// 点赞总数（`LIKE_INFO_V3_UPDATE.click_count`）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub likes: Option<u64>,

    // ---- 房间静默 / 禁言（RoomMuteOn/Off / UserBlock）----
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute_level: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute_length: Option<u32>,
    /// 禁言操作者：1 房管，2 主播
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operator: Option<u32>,
    /// 禁言到期时间（Unix 秒）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_expired: Option<u64>,
    /// 禁言时长的人类可读文本
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_period: Option<String>,

    // ---- 房管（ModAssign / ModRevoke / ModList）----
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#mod: Option<u64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub mods: Vec<u64>,

    // ---- 通用通知与特效弹幕（Notice / EffectMessage）----
    /// 富文本分段原始数据
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_raw: Option<Value>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub terminals: Vec<u64>,

    // ---- 天选抽奖（LotteryStart / LotteryResult）----
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_to_join: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_num: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift_count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift_price: Option<u64>,

    // ---- 红包（RedEnvelopeStart / RedEnvelopeResult）----
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_normalized: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_for_users: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_for_streamer: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// 中奖名单 / 礼物列表等
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rewards: Option<Value>,
    /// MVP 数量
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mvp_amount: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mvp_icon: Option<String>,

    // ---- 开播（LiveStart）----
    /// 是否是进入房间时补发的开播事件
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial: Option<bool>,
    /// 特殊直播类型（`special_types`）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special_types: Option<Value>,

    // ---- 在线榜（OnlineRankUpdate）----
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank_type: Option<String>,
}

impl EventExtra {
    /// 空 extra，供既有解析器保持构造简洁。
    pub fn empty() -> Self {
        Self::default()
    }
}
