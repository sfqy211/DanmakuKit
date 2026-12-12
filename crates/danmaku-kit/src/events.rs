//! 扩展事件的解析器。
//!
//! 逐命令移植自 `@laplace.live/chat-sdk` 的解析器（Apache-2.0），保持字段语义
//! 与时间单位一致；输出统一为 [`DanmakuEvent`]，事件专属字段放在 `extra`。
//!
//! 与上游的差异只有一处：时间统一为 Unix **秒**（上游用毫秒），id 也按本地
//! 契约的 `{kind}-{room}-…` 形式生成，便于与既有记录去重。

use crate::message::{DanmakuEvent, EventExtra, Medal};
use crate::protocol::{parse_object_medal, system_unix_now, to_unix_seconds, value_as_u64};
use crate::util::{duration_by_price, enforce_https, generate_laplace_uid, resolve_uid};
use serde_json::Value;

/// 构造一条最小事件，其余字段由调用方按需覆盖。
fn base(event_type: &str, id: String, room_id: u64, timestamp: u64) -> DanmakuEvent {
    DanmakuEvent {
        id,
        room_id,
        event_type: event_type.to_string(),
        username: String::new(),
        content: String::new(),
        content_trans: None,
        timestamp,
        avatar: None,
        medal: None,
        wealth_level: None,
        uid: 0,
        color: 16_777_215,
        guard_level: 0,
        is_admin: false,
        dm_type: 0,
        price: None,
        gift_name: None,
        count: None,
        background_color: None,
        background_bottom_color: None,
        background_price_color: None,
        message_font_color: None,
        background_image: None,
        emots: None,
        emoticon_options: None,
        reply_uid: None,
        reply_username: None,
        contribution_rank: None,
        bubble_color: None,
        extra: EventExtra::default(),
    }
}

/// 从 `uinfo.medal` 取勋章（`INTERACT_WORD`、`ENTRY_EFFECT` 等共用）。
fn uinfo_medal(uinfo: &Value) -> Option<Medal> {
    let medal = uinfo.get("medal")?;
    let name = medal
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    (!name.trim().is_empty()).then(|| Medal {
        name: name.to_string(),
        level: medal.get("level").and_then(value_as_u64).unwrap_or(0),
        is_light: medal.get("is_light").and_then(value_as_u64).unwrap_or(0) as u8,
    })
}

// ============================ 房间与状态 ============================

/// `ONLINE_RANK_COUNT`：在线观众数。
pub fn parse_online_update(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = system_unix_now();
    let count = data.get("count").and_then(value_as_u64).unwrap_or(0);
    let online = data.get("online_count").and_then(value_as_u64).unwrap_or(0);

    let mut event = base(
        "online",
        format!("online-{room_id}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.content = format!("{count} 高能榜");
    event.count = Some(count as u32);
    event.extra.online = Some(online);
    Some(event)
}

/// `LIKE_INFO_V3_UPDATE`：点赞总数。
pub fn parse_likes_update(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = system_unix_now();
    let likes = data.get("click_count").and_then(value_as_u64).unwrap_or(0);

    let mut event = base(
        "likes",
        format!("likes-{room_id}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.content = format!("{likes} 点赞");
    event.extra.likes = Some(likes);
    Some(event)
}

/// `WATCHED_CHANGE`：看过人数。
pub fn parse_watched_update(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = system_unix_now();
    let watched = data.get("num").and_then(value_as_u64).unwrap_or(0);

    let mut event = base(
        "watched",
        format!("watched-{room_id}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.content = format!("观看人数 {watched}");
    event.extra.watched = Some(watched);
    Some(event)
}

/// `ROOM_REAL_TIME_MESSAGE_UPDATE`：实时粉丝数与粉丝团人数。
pub fn parse_room_meta_update(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = system_unix_now();

    let mut event = base(
        "roomMeta",
        format!("room-meta-{room_id}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.content = "直播间基本信息更新".to_string();
    event.extra.fans = data.get("fans").and_then(value_as_u64);
    event.extra.fansclub = data.get("fans_club").and_then(value_as_u64);
    Some(event)
}

/// `ROOM_CHANGE`：分区与标题变更。
pub fn parse_room_name_update(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = system_unix_now();
    let title = data
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or_default();

    let mut event = base(
        "roomName",
        format!("room-name-{room_id}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.content = title.to_string();
    event.extra.area = data
        .get("area_name")
        .and_then(Value::as_str)
        .map(str::to_string);
    event.extra.parent_area = data
        .get("parent_area_name")
        .and_then(Value::as_str)
        .map(str::to_string);
    // area_id 用于判断「分区是否真的变了」：名称可能重复，ID 不会。
    event.extra.area_id = data.get("area_id").and_then(value_as_u64);
    event.extra.parent_area_id = data.get("parent_area_id").and_then(value_as_u64);
    Some(event)
}

/// `ROOM_SILENT_ON`：房间开启静默。
pub fn parse_room_mute_on(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    parse_room_mute(command, room_id, "roomMuteOn")
}

/// `ROOM_SILENT_OFF`：房间解除静默。
pub fn parse_room_mute_off(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    parse_room_mute(command, room_id, "roomMuteOff")
}

fn parse_room_mute(command: &Value, room_id: u64, event_type: &str) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = system_unix_now();

    let mut event = base(
        event_type,
        format!("{event_type}-{room_id}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.content = data
        .get("msg")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.extra.mute_by = data.get("type").and_then(Value::as_str).map(str::to_string);
    event.extra.mute_level = data
        .get("level")
        .and_then(value_as_u64)
        .map(|value| value as u32);
    event.extra.mute_length = data
        .get("second")
        .and_then(value_as_u64)
        .map(|value| value as u32);
    Some(event)
}

/// `ROOM_BLOCK_MSG`：用户被禁言。
pub fn parse_user_block(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = system_unix_now();
    let uid = data.get("uid").and_then(value_as_u64).unwrap_or(0);
    let block_expired = data.get("block_expired").and_then(value_as_u64);

    let mut event = base(
        "userBlock",
        format!("user-block-{room_id}-{uid}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.uid = uid;
    event.username = data
        .get("uname")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.content = format!("{} 已被禁言", event.username);
    event.extra.operator = data
        .get("operator")
        .and_then(value_as_u64)
        .map(|value| value as u32);
    // 契约内所有事件时间统一为 Unix 秒，这里不做毫秒转换
    event.extra.block_expired = block_expired;
    event.extra.valid_period = data
        .get("vaild_period")
        .and_then(Value::as_str)
        .map(str::to_string);
    Some(event)
}

/// `WARNING`：超管警告。
pub fn parse_live_warning(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    parse_simple_room_message(command, room_id, "liveWarning", "直播警告")
}

/// `CUT_OFF`：直播被切断。
pub fn parse_live_cutoff(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    parse_simple_room_message(command, room_id, "liveCutoff", "直播被切断")
}

fn parse_simple_room_message(
    command: &Value,
    room_id: u64,
    event_type: &str,
    fallback: &str,
) -> Option<DanmakuEvent> {
    let timestamp = system_unix_now();
    let content = command
        .get("msg")
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
        .unwrap_or(fallback);

    let mut event = base(
        event_type,
        format!("{event_type}-{room_id}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.content = content.to_string();
    Some(event)
}

/// `CUT_OFF_V2`：直播被切断（现代版本）。
///
/// 相比老的 `CUT_OFF`（只有 `msg` 和 `roomid`），V2 带 `data.timestamp`
/// （服务端 Unix 秒）与结构化的处罚原因，因此归档只认 V2。
pub fn parse_live_cutoff_v2(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = data
        .get("timestamp")
        .and_then(value_as_u64)
        .map(to_unix_seconds)
        .filter(|value| *value > 0)?;

    // 正文在 cut_off_data.cut_off_message_list[*]，取「违规原因」那条作内容。
    let messages = data
        .get("cut_off_data")
        .and_then(|d| d.get("cut_off_message_list"))
        .and_then(Value::as_array);
    let reason = messages
        .and_then(|list| {
            list.iter()
                .find(|item| {
                    item.get("label").and_then(Value::as_str) == Some("违规原因")
                })
                .and_then(|item| item.get("content"))
                .and_then(Value::as_str)
        })
        .or_else(|| {
            messages.and_then(|list| {
                list.first()
                    .and_then(|item| item.get("content"))
                    .and_then(Value::as_str)
            })
        })
        .unwrap_or("直播被切断");

    let mut event = base(
        "liveCutoff",
        format!("live-cutoff-{room_id}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.content = reason.to_string();
    Some(event)
}

/// `SYSTEM_MSG`：LAPLACE 内部系统消息。
pub fn parse_system_msg(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let timestamp = to_unix_seconds(
        command
            .get("timestamp")
            .and_then(value_as_u64)
            .unwrap_or_else(system_unix_now),
    );

    let mut event = base(
        "system",
        format!("system-{room_id}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.username = command
        .get("username")
        .and_then(Value::as_str)
        .unwrap_or("系统消息")
        .to_string();
    event.content = command
        .get("message")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("直播间已连接：{room_id}"));
    Some(event)
}

/// `COMMON_NOTICE_DANMAKU`：通用通知（大乱斗、礼物公告等）。
pub fn parse_notice(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let segments = data.get("content_segments")?.as_array()?;
    let timestamp = system_unix_now();

    // 只拼接 type == 1 的文本段；上游注释指出 text 可能重复下发
    let content: String = segments
        .iter()
        .filter(|segment| segment.get("type").and_then(value_as_u64) == Some(1))
        .filter_map(|segment| segment.get("text").and_then(Value::as_str))
        .collect();

    let terminals: Vec<u64> = data
        .get("terminals")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(value_as_u64).collect())
        .unwrap_or_default();

    let mut event = base(
        "notice",
        format!("notice-{room_id}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.content = content;
    event.extra.message_raw = Some(Value::Array(segments.clone()));
    event.extra.terminals = terminals;
    Some(event)
}

// ============================ 互动与特效 ============================

/// `ENTRY_EFFECT`：舰长进场特效。
pub fn parse_entry_effect(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let uid = data.get("uid").and_then(value_as_u64).unwrap_or(0);
    let uinfo = data.get("uinfo");
    let processed_uid = resolve_uid(uid, uinfo);
    let trigger_time = data
        .get("trigger_time")
        .and_then(value_as_u64)
        .unwrap_or_else(system_unix_now);
    let timestamp = to_unix_seconds(trigger_time);

    let mut event = base(
        "entryEffect",
        format!("entry-effect-{room_id}-{processed_uid}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.uid = processed_uid.max(0) as u64;
    event.username = uinfo
        .and_then(|info| info.get("base"))
        .and_then(|base| base.get("name"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.content = data
        .get("copy_writing_v2")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.avatar =
        Some(enforce_https(data.get("face").and_then(Value::as_str))).filter(|url| !url.is_empty());
    event.guard_level = data
        .get("privilege_type")
        .and_then(value_as_u64)
        .unwrap_or(0) as u8;
    event.medal = uinfo.and_then(uinfo_medal);
    event.wealth_level = data
        .get("wealthy_info")
        .and_then(|info| info.get("level"))
        .and_then(value_as_u64);
    event.extra.text_color = data
        .get("copy_color")
        .and_then(Value::as_str)
        .map(str::to_string);
    event.extra.name_color = data
        .get("highlight_color")
        .and_then(Value::as_str)
        .map(str::to_string);
    event.extra.duration = data.get("effective_time").and_then(value_as_u64);
    event.extra.background = data
        .get("basemap_url")
        .and_then(Value::as_str)
        .or_else(|| data.get("web_basemap_url").and_then(Value::as_str))
        .map(str::to_string);
    event.extra.background_animated = data
        .get("web_dynamic_url_webp")
        .and_then(Value::as_str)
        .map(str::to_string);
    event.extra.business = data
        .get("business")
        .and_then(value_as_u64)
        .map(|value| value as u32);
    event.extra.show_avatar = data
        .get("show_avatar")
        .and_then(value_as_u64)
        .map(|value| value as u32);
    event.extra.show_wealth_medal = Some(
        data.get("wealthy_info")
            .and_then(|info| info.get("level"))
            .and_then(value_as_u64)
            .is_some_and(|level| level > 0),
    );
    event.extra.effect_id = data
        .get("id")
        .and_then(value_as_u64)
        .map(|value| value as u32);
    Some(event)
}

/// `EFFECT_DANMAKU_MSG`：特效弹幕（如春节万福贺岁）。
pub fn parse_effect_danmaku(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let goods = data.get("goods_info")?;
    let sender = data.get("sender_uinfo")?;
    let uid = sender.get("uid").and_then(value_as_u64).unwrap_or(0);
    let timestamp = to_unix_seconds(
        command
            .get("send_time")
            .and_then(value_as_u64)
            .unwrap_or_else(system_unix_now),
    );

    let action = goods.get("action").and_then(Value::as_str).unwrap_or("");
    let name = goods.get("name").and_then(Value::as_str).unwrap_or("");
    let num = goods.get("num").and_then(Value::as_str).unwrap_or("");
    let prefix = goods.get("prefix").and_then(Value::as_str).unwrap_or("");
    let text = goods.get("text").and_then(Value::as_str).unwrap_or("");

    let mut event = base(
        "effectMessage",
        format!("effect-message-{room_id}-{uid}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.uid = resolve_uid(uid, Some(sender)).max(0) as u64;
    event.username = sender
        .get("base")
        .and_then(|base| base.get("name"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.avatar = sender
        .get("base")
        .and_then(|base| base.get("face"))
        .and_then(Value::as_str)
        .map(|face| enforce_https(Some(face)));
    event.guard_level = sender
        .get("guard")
        .and_then(|guard| guard.get("level"))
        .and_then(value_as_u64)
        .unwrap_or(0) as u8;
    event.wealth_level = sender
        .get("wealth")
        .and_then(|wealth| wealth.get("level"))
        .and_then(value_as_u64);
    event.medal = uinfo_medal(sender);
    event.content = [action, name, num, prefix, text]
        .iter()
        .filter(|part| !part.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    event.extra.message_raw = Some(serde_json::json!({
        "action": action,
        "img": goods.get("img").cloned().unwrap_or(Value::Null),
        // 上游把 num 的 `x` 换成 `×`
        "num": num.replace('x', "×"),
        "name": name,
        "prefix": prefix,
        "text": text,
    }));
    Some(event)
}

/// `USER_VIRTUAL_MVP`：虚拟 MVP（B 站已弃用，仅为兼容旧数据）。
pub fn parse_mvp(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let uid = data.get("uid").and_then(value_as_u64).unwrap_or(0);
    let timestamp = to_unix_seconds(
        data.get("timestamp")
            .and_then(value_as_u64)
            .unwrap_or_else(system_unix_now),
    );
    let price = data.get("goods_price").and_then(value_as_u64).unwrap_or(0);
    let yuan = price as f64 / 1000.0;

    let mut event = base(
        "mvp",
        format!("{timestamp}-{room_id}-{uid}"),
        room_id,
        timestamp,
    );
    event.uid = uid;
    event.username = data
        .get("uname")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.content = data
        .get("goods_name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.guard_level = data
        .get("user_guard_level")
        .and_then(value_as_u64)
        .unwrap_or(0) as u8;
    event.price = Some(price as u32);
    event.extra.action_text = data
        .get("action")
        .and_then(Value::as_str)
        .map(str::to_string);
    event.extra.price_normalized = Some(yuan);
    event.extra.mvp_amount = data
        .get("goods_num")
        .and_then(value_as_u64)
        .map(|value| value as u32);
    event.extra.mvp_icon = data
        .get("goods_icon")
        .and_then(Value::as_str)
        .map(|icon| enforce_https(Some(icon)));
    event.extra.effect_id = data
        .get("effect_id")
        .and_then(value_as_u64)
        .map(|value| value as u32);
    event.extra.duration = Some(duration_by_price(yuan));
    Some(event)
}

/// `room_admin_entrance`：新增房管。
pub fn parse_mod_assign(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    parse_mod_change(command, room_id, "modAssign")
}

/// `ROOM_ADMIN_REVOKE`：撤销房管。
pub fn parse_mod_revoke(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    parse_mod_change(command, room_id, "modRevoke")
}

fn parse_mod_change(command: &Value, room_id: u64, event_type: &str) -> Option<DanmakuEvent> {
    // 这两种命令的载荷直接放在根节点（没有 data 包裹）
    let payload = command.get("data").unwrap_or(command);
    let timestamp = system_unix_now();
    let target = payload.get("uid").and_then(value_as_u64).unwrap_or(0);

    let mut event = base(
        event_type,
        format!("{event_type}-{room_id}-{target}-{timestamp}"),
        room_id,
        timestamp,
    );
    let message = payload
        .get("msg")
        .and_then(Value::as_str)
        .unwrap_or_default();
    event.content = format!("{message} {target}").trim().to_string();
    event.extra.r#mod = Some(target);
    Some(event)
}

/// `ROOM_ADMINS`：当前房管列表。
pub fn parse_mod_list(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let payload = command.get("data").unwrap_or(command);
    let timestamp = system_unix_now();

    let mods: Vec<u64> = payload
        .get("uids")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(value_as_u64).collect())
        .unwrap_or_default();

    let mut event = base(
        "modList",
        format!("mod-list-{room_id}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.content = "当前房管".to_string();
    event.extra.mods = mods;
    Some(event)
}

/// `RECALL_DANMU_MSG`：弹幕被撤回。
pub fn parse_recall_danmaku(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = system_unix_now();
    let target_id = data.get("target_id").and_then(value_as_u64).unwrap_or(0);
    let recall_type = data.get("recall_type").and_then(value_as_u64).unwrap_or(0);

    let mut event = base(
        "recall",
        format!("recall-{room_id}-{target_id}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.uid = target_id;
    event.extra.recall_type = Some(recall_type as u32);
    event.extra.target_id = Some(target_id.to_string());
    Some(event)
}

/// `SUPER_CHAT_MESSAGE_DELETE`：SC 被删除。
pub fn parse_super_chat_delete(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = system_unix_now();
    let sc_ids: Vec<u64> = data
        .get("ids")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(value_as_u64).collect())
        .unwrap_or_default();
    if sc_ids.is_empty() {
        return None;
    }

    let mut event = base(
        "superChatDelete",
        format!("superchat-delete-{room_id}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.extra.sc_ids = sc_ids;
    Some(event)
}

// ============================ 抽奖与红包 ============================

/// `ANCHOR_LOT_START`：天选时刻开始。
pub fn parse_lottery_start(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = to_unix_seconds(
        data.get("current_time")
            .and_then(value_as_u64)
            .unwrap_or_else(system_unix_now),
    );
    let lot_id = data.get("id").and_then(value_as_u64).unwrap_or(0);
    let award_name = data
        .get("award_name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let danmu = data
        .get("danmu")
        .and_then(Value::as_str)
        .unwrap_or_default();

    let mut event = base(
        "lotteryStart",
        format!("lottery-start-{room_id}-{lot_id}"),
        room_id,
        timestamp,
    );
    event.content = format!("{award_name}：{danmu}");
    event.extra.duration = data.get("max_time").and_then(value_as_u64);
    event.extra.message_to_join = Some(danmu.to_string());
    event.extra.requirement = data
        .get("require_text")
        .and_then(Value::as_str)
        .map(str::to_string);
    event.extra.reward_name = Some(award_name.to_string());
    event.extra.reward_num = data
        .get("award_num")
        .and_then(value_as_u64)
        .map(|value| value as u32);
    event.extra.reward_image = data
        .get("award_image")
        .and_then(Value::as_str)
        .map(str::to_string);
    event.gift_name = data
        .get("gift_name")
        .and_then(Value::as_str)
        .map(str::to_string);
    event.extra.gift_count = data
        .get("gift_num")
        .and_then(value_as_u64)
        .map(|value| value as u32);
    event.extra.gift_id = data.get("gift_id").and_then(value_as_u64);
    let gift_price = data.get("gift_price").and_then(value_as_u64);
    event.extra.gift_price = gift_price;
    event.extra.price_normalized = gift_price.map(|price| price as f64 / 1000.0);
    Some(event)
}

/// `ANCHOR_LOT_AWARD`：天选中奖名单。
pub fn parse_lottery_result(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = system_unix_now();
    let lot_id = data.get("id").and_then(value_as_u64).unwrap_or(0);

    let mut event = base(
        "lotteryResult",
        format!("lottery-result-{room_id}-{lot_id}"),
        room_id,
        timestamp,
    );
    event.content = "天选时刻中奖名单".to_string();
    event.extra.reward_name = data
        .get("award_name")
        .and_then(Value::as_str)
        .map(str::to_string);
    event.extra.reward_num = data
        .get("award_num")
        .and_then(value_as_u64)
        .map(|value| value as u32);
    event.extra.reward_image = data
        .get("award_image")
        .and_then(Value::as_str)
        .map(str::to_string);
    // 中奖用户匿名时同样派生出稳定的负数 uid
    let winners = data
        .get("award_users")
        .and_then(Value::as_array)
        .map(|users| {
            users
                .iter()
                .map(|user| {
                    let mut user = user.clone();
                    if let Some(object) = user.as_object_mut() {
                        let uid = object.get("uid").and_then(value_as_u64).unwrap_or(0);
                        let resolved = resolve_uid(uid, Some(&Value::Object(object.clone())));
                        object.insert("uid".into(), Value::from(resolved));
                    }
                    user
                })
                .collect()
        })
        .unwrap_or_default();
    event.extra.list = Some(Value::Array(winners));
    Some(event)
}

/// `POPULARITY_RED_POCKET_START` / `_V2_START`：红包开始。
pub fn parse_red_envelope_start(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = to_unix_seconds(
        data.get("current_time")
            .and_then(value_as_u64)
            .unwrap_or_else(system_unix_now),
    );
    let lot_id = data.get("lot_id").and_then(value_as_u64).unwrap_or(0);

    // 礼物红包按 80% 折算给用户，上舰红包不折算
    let is_guard_envelope = data
        .get("awards")
        .and_then(Value::as_array)
        .is_some_and(|awards| {
            awards
                .iter()
                .any(|award| award.get("gift_id").and_then(value_as_u64) == Some(0))
        });
    let total_price = data.get("total_price").and_then(value_as_u64).unwrap_or(0);
    let price = total_price as f64 / 1000.0;
    let sender_uid = data.get("sender_uid").and_then(value_as_u64).unwrap_or(0);
    let sender_uinfo = data.get("sender_uinfo");

    let mut event = base(
        "redEnvelopeStart",
        format!("red-envelope-start-{room_id}-{lot_id}"),
        room_id,
        timestamp,
    );
    event.uid = resolve_uid(sender_uid, sender_uinfo).max(0) as u64;
    event.username = data
        .get("sender_name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.avatar = data
        .get("sender_face")
        .and_then(Value::as_str)
        .map(|face| enforce_https(Some(face)));
    event.content = data
        .get("danmu")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.price = Some(total_price as u32);
    event.extra.list = data.get("awards").cloned();
    event.extra.price_normalized = Some(if is_guard_envelope {
        price
    } else {
        price / 0.8
    });
    event.extra.price_for_users = Some(price);
    event.extra.price_for_streamer = Some(if is_guard_envelope {
        price
    } else {
        (price / 0.8) * 0.2
    });
    event.extra.duration = data.get("last_time").and_then(value_as_u64);
    event.extra.icon = data
        .get("animation_icon_url")
        .and_then(Value::as_str)
        .filter(|url| !url.is_empty())
        .or_else(|| data.get("icon_url").and_then(Value::as_str))
        .map(str::to_string);
    Some(event)
}

/// `POPULARITY_RED_POCKET_WINNER_LIST` / `_V2_WINNER_LIST`：红包中奖名单。
pub fn parse_red_envelope_result(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = system_unix_now();
    let lot_id = data.get("lot_id").and_then(value_as_u64).unwrap_or(0);

    let mut event = base(
        "redEnvelopeResult",
        format!("red-envelope-result-{room_id}-{lot_id}"),
        room_id,
        timestamp,
    );
    event.content = "红包中奖名单".to_string();
    event.extra.list = data.get("winner_info").cloned();
    event.extra.rewards = data.get("awards").cloned();
    event.extra.price_normalized = Some(0.0);
    Some(event)
}

// ============================ 在线榜 ============================

/// `ONLINE_RANK_V2`：JSON 形式的高能榜。
pub fn parse_online_rank_update(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = system_unix_now();
    let list = data.get("online_list")?.as_array()?;

    let resolved: Vec<Value> = list
        .iter()
        .map(|item| {
            let mut item = item.clone();
            if let Some(object) = item.as_object_mut() {
                let uid = object.get("uid").and_then(value_as_u64).unwrap_or(0);
                let uinfo = object.get("uinfo").cloned();
                let resolved_uid = resolve_uid(uid, uinfo.as_ref());
                object.insert("uid".into(), Value::from(resolved_uid));
            }
            item
        })
        .collect();

    let mut event = base(
        "onlineRank",
        format!("online-rank-{room_id}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.content = "在线榜".to_string();
    event.extra.list = Some(Value::Array(resolved));
    event.extra.rank_type = data
        .get("rank_type")
        .and_then(Value::as_str)
        .map(str::to_string);
    Some(event)
}

/// `ONLINE_RANK_V3`：protobuf 形式的高能榜（`data.pb` 为 base64）。
pub fn parse_online_rank_update_v3(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    use base64::Engine as _;

    let pb = command
        .get("data")
        .and_then(|data| data.get("pb"))
        .and_then(Value::as_str)?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(pb).ok()?;
    let root = crate::pb::decode_message(&bytes).ok()?;

    let timestamp = system_unix_now();
    let entries: Vec<Value> = root
        .get_messages(3)
        .into_iter()
        .map(|entry| {
            let uid = entry.get_u64(1).unwrap_or(0);
            let uinfo = entry.get_message(8);
            let resolved_uid = resolve_uid(uid, uinfo.as_ref().map(pb_message_as_json).as_ref());
            serde_json::json!({
                "uid": resolved_uid,
                "face": entry.get_str(2).unwrap_or_default(),
                "score": entry.get_str(3).unwrap_or_default(),
                "uname": entry.get_str(4).unwrap_or_default(),
                "rank": entry.get_u64(5).unwrap_or(0),
                "guard_level": entry.get_u64(6).unwrap_or(0),
                "is_mystery": entry.get_u64(7).unwrap_or(0) != 0,
            })
        })
        .collect();

    let mut event = base(
        "onlineRank",
        format!("online-rank-{room_id}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.content = "在线榜".to_string();
    event.extra.list = Some(Value::Array(entries));
    event.extra.rank_type = Some(root.get_str(1).unwrap_or_default().to_string());
    Some(event)
}

/// 把 protobuf 消息转成足以读取 `anon` 的 JSON 形状。
fn pb_message_as_json(message: &crate::pb::PbMessage) -> Value {
    let mut object = serde_json::Map::new();
    if let Some(anon) = message.get_message(9) {
        // UInfoAnon: 1 type, 2 anon_uid, 3 anon_key_ver, 4 uinfo_cipher, 5 masked
        if let Some(anon_uid) = anon.get_str(2) {
            object.insert(
                "anon".into(),
                serde_json::json!({
                    "type": anon.get_u64(1).unwrap_or(0),
                    "anon_uid": anon_uid,
                    "anon_key_ver": anon.get_str(3).unwrap_or_default(),
                    "uinfo_cipher": anon.get_str(4).unwrap_or_default(),
                    "masked": anon.get_u64(5).unwrap_or(0) != 0,
                }),
            );
        }
    }
    Value::Object(object)
}

// ============================ 开放平台 ============================

/// `LIVE_OPEN_PLATFORM_DM`：开放平台弹幕。
pub fn parse_open_platform_message(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = to_unix_seconds(data.get("timestamp").and_then(value_as_u64)?);
    let open_id = data.get("open_id").and_then(Value::as_str);
    let raw_uid = data.get("uid").and_then(value_as_u64).unwrap_or(0);
    let luid = generate_laplace_uid(open_id, raw_uid);
    let msg_id = data
        .get("msg_id")
        .and_then(Value::as_str)
        .unwrap_or_default();

    let mut event = base(
        "danmaku",
        format!("{msg_id}-{room_id}-{luid}"),
        room_id,
        timestamp,
    );
    event.uid = luid;
    event.username = data
        .get("uname")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.content = data
        .get("msg")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.avatar = data
        .get("uface")
        .and_then(Value::as_str)
        .map(|face| enforce_https(Some(face)));
    event.guard_level = data.get("guard_level").and_then(value_as_u64).unwrap_or(0) as u8;
    event.is_admin = data
        .get("is_admin")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    event.medal = Some(Medal {
        name: data
            .get("fans_medal_name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        level: data
            .get("fans_medal_level")
            .and_then(value_as_u64)
            .unwrap_or(0),
        is_light: u8::from(
            data.get("fans_medal_wearing_status")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        ),
    });
    event.extra.user_type = Some(if event.is_admin { 1 } else { 0 });
    event.extra.send_type = Some(0);

    // 回复信息只在 open_id 非空时存在
    if let Some(reply_open_id) = data
        .get("reply_open_id")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
    {
        event.reply_uid = Some(generate_laplace_uid(Some(reply_open_id), 0));
        event.reply_username = data
            .get("reply_uname")
            .and_then(Value::as_str)
            .map(str::to_string);
    }
    if let Some(emoji) = data
        .get("emoji_img_url")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
    {
        event.emots = Some(serde_json::json!({
            "[表情]": { "url": enforce_https(Some(emoji)) }
        }));
    }
    Some(event)
}

/// `LIVE_OPEN_PLATFORM_SEND_GIFT`：开放平台礼物。
pub fn parse_open_platform_gift(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = to_unix_seconds(data.get("timestamp").and_then(value_as_u64)?);
    let open_id = data.get("open_id").and_then(Value::as_str);
    let raw_uid = data.get("uid").and_then(value_as_u64).unwrap_or(0);
    let luid = generate_laplace_uid(open_id, raw_uid);
    let gift_num = data.get("gift_num").and_then(value_as_u64).unwrap_or(1);
    let unit_price = data
        .get("r_price")
        .or_else(|| data.get("price"))
        .and_then(value_as_u64)
        .unwrap_or(0);
    let total = unit_price * gift_num;
    let gift_name = data
        .get("gift_name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let combo_id = data
        .get("combo_info")
        .and_then(|info| info.get("combo_id"))
        .and_then(Value::as_str)
        .map(|combo| combo.rsplit(':').next().unwrap_or(combo))
        .unwrap_or_default();

    let mut event = base(
        "gift",
        format!(
            "{timestamp}:{room_id}:{combo_id}:{}:{}",
            data.get("gift_id").and_then(value_as_u64).unwrap_or(0),
            data.get("combo_info")
                .and_then(|info| info.get("combo_count"))
                .and_then(value_as_u64)
                .unwrap_or(1)
                * data
                    .get("combo_info")
                    .and_then(|info| info.get("combo_base_num"))
                    .and_then(value_as_u64)
                    .unwrap_or(1)
                * unit_price
                / 1000
        ),
        room_id,
        timestamp,
    );
    event.uid = luid;
    event.username = data
        .get("uname")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.avatar = data
        .get("uface")
        .and_then(Value::as_str)
        .map(|face| enforce_https(Some(face)));
    event.content = format!("投喂了 {gift_name} ×{gift_num}");
    event.gift_name = Some(gift_name.to_string());
    event.count = Some(gift_num as u32);
    event.price = Some(total as u32);
    event.guard_level = data.get("guard_level").and_then(value_as_u64).unwrap_or(0) as u8;
    event.medal = Some(Medal {
        name: data
            .get("fans_medal_name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        level: data
            .get("fans_medal_level")
            .and_then(value_as_u64)
            .unwrap_or(0),
        is_light: u8::from(
            data.get("fans_medal_wearing_status")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        ),
    });
    event.extra.coin_type = Some(
        if data.get("paid").and_then(Value::as_bool).unwrap_or(false) {
            "gold"
        } else {
            "silver"
        }
        .to_string(),
    );
    event.extra.gift_action = Some("投喂".to_string());
    event.extra.gift_icon = data
        .get("gift_icon")
        .and_then(Value::as_str)
        .filter(|icon| !icon.is_empty())
        .map(str::to_string);
    event.extra.gift_remain = Some(0);
    event.extra.biz_source = Some("Live".to_string());
    event.extra.duration = Some(duration_by_price(total as f64 / 1000.0));
    event.extra.price_normalized = Some(total as f64 / 1000.0);
    Some(event)
}

/// `LIVE_OPEN_PLATFORM_SUPER_CHAT`：开放平台醒目留言。
pub fn parse_open_platform_super_chat(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = to_unix_seconds(data.get("timestamp").and_then(value_as_u64)?);
    let open_id = data.get("open_id").and_then(Value::as_str);
    let raw_uid = data.get("uid").and_then(value_as_u64).unwrap_or(0);
    let luid = generate_laplace_uid(open_id, raw_uid);
    let message_id = data.get("message_id").and_then(value_as_u64);
    let rmb = data.get("rmb").and_then(value_as_u64).unwrap_or(0);
    let start = data.get("start_time").and_then(value_as_u64).unwrap_or(0);
    let end = data.get("end_time").and_then(value_as_u64).unwrap_or(0);

    let mut event = base(
        "superChat",
        format!("{timestamp}:{room_id}:{}", message_id.unwrap_or_default()),
        room_id,
        timestamp,
    );
    event.uid = luid;
    event.username = data
        .get("uname")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.content = data
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.avatar = data
        .get("uface")
        .and_then(Value::as_str)
        .map(|face| enforce_https(Some(face)));
    event.price = Some(rmb as u32);
    event.guard_level = data.get("guard_level").and_then(value_as_u64).unwrap_or(0) as u8;
    event.gift_name = Some("醒目留言".to_string());
    event.count = Some(1);
    event.medal = Some(Medal {
        name: data
            .get("fans_medal_name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        level: data
            .get("fans_medal_level")
            .and_then(value_as_u64)
            .unwrap_or(0),
        is_light: u8::from(
            data.get("fans_medal_wearing_status")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        ),
    });
    event.extra.sc_id = message_id;
    event.extra.sc_name = Some("醒目留言".to_string());
    event.extra.sc_amount = Some(1);
    event.extra.deleted = Some(false);
    event.extra.duration = end.checked_sub(start);
    event.extra.price_normalized = Some(rmb as f64);
    Some(event)
}

/// `LIVE_OPEN_PLATFORM_LIKE`：开放平台点赞。
pub fn parse_open_platform_like(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = to_unix_seconds(data.get("timestamp").and_then(value_as_u64)?);
    let open_id = data.get("open_id").and_then(Value::as_str);
    let raw_uid = data.get("uid").and_then(value_as_u64).unwrap_or(0);
    let luid = generate_laplace_uid(open_id, raw_uid);

    let mut event = base(
        "like",
        format!("like-{room_id}-{luid}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.uid = luid;
    event.username = data
        .get("uname")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.content = data
        .get("like_text")
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
        .unwrap_or("为主播点赞了")
        .to_string();
    event.avatar = data
        .get("uface")
        .and_then(Value::as_str)
        .map(|face| enforce_https(Some(face)));
    event.guard_level = data.get("guard_level").and_then(value_as_u64).unwrap_or(0) as u8;
    event.count = Some(1);
    Some(event)
}

/// `LIVE_OPEN_PLATFORM_LIVE_ROOM_ENTER`：开放平台进场。
pub fn parse_open_platform_interaction(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = to_unix_seconds(data.get("timestamp").and_then(value_as_u64)?);
    let open_id = data.get("open_id").and_then(Value::as_str);
    let raw_uid = data.get("uid").and_then(value_as_u64).unwrap_or(0);
    let luid = generate_laplace_uid(open_id, raw_uid);

    let mut event = base(
        "entry",
        format!("interact-{room_id}-{luid}-{timestamp}"),
        room_id,
        timestamp,
    );
    event.uid = luid;
    event.username = data
        .get("uname")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.content = "进入了直播间".to_string();
    event.avatar = data
        .get("uface")
        .and_then(Value::as_str)
        .map(|face| enforce_https(Some(face)));
    // 开放平台只下发进场事件，action 固定为 1
    event.extra.action = Some(1);
    Some(event)
}

/// `LIVE_OPEN_PLATFORM_GUARD`：开放平台上舰。
pub fn parse_open_platform_guard(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = to_unix_seconds(data.get("timestamp").and_then(value_as_u64)?);
    let user = data.get("user_info")?;
    let open_id = user.get("open_id").and_then(Value::as_str);
    let raw_uid = user.get("uid").and_then(value_as_u64).unwrap_or(0);
    let luid = generate_laplace_uid(open_id, raw_uid);
    let guard_level = data.get("guard_level").and_then(value_as_u64).unwrap_or(0);
    let guard_num = data.get("guard_num").and_then(value_as_u64).unwrap_or(1);
    let (guard_name, guard_price) = crate::util::guard_info(guard_level);
    let unit_price = data
        .get("price")
        .and_then(value_as_u64)
        .unwrap_or(guard_price);
    let total = unit_price * guard_num;

    let mut event = base(
        "guard",
        format!(
            "{timestamp}:{room_id}:{}:{total}",
            user.get("uname")
                .and_then(Value::as_str)
                .unwrap_or_default()
        ),
        room_id,
        timestamp,
    );
    event.uid = luid;
    event.username = user
        .get("uname")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    event.content = format!("开通了 {guard_name} ×{guard_num}");
    event.avatar = user
        .get("uface")
        .and_then(Value::as_str)
        .map(|face| enforce_https(Some(face)));
    event.guard_level = guard_level as u8;
    event.gift_name = Some(guard_name.to_string());
    event.count = Some(guard_num as u32);
    event.price = Some(total as u32);
    event.extra.toast_type = Some(guard_level as u32);
    event.extra.toast_amount = Some(guard_num as u32);
    event.extra.toast_amount_unit = data
        .get("guard_unit")
        .and_then(Value::as_str)
        .map(str::to_string);
    event.extra.toast_name = Some(guard_name.to_string());
    event.extra.toast_total_count = Some(0);
    event.extra.toast_id = Some(0);
    event.extra.effect_id = Some(0);
    event.extra.price_normalized = Some(unit_price as f64 / 1000.0 * guard_num as f64);
    event.extra.duration = Some(duration_by_price(unit_price as f64 / 1000.0));
    Some(event)
}

/// `LIVE_OPEN_PLATFORM_LIVE_START`：开放平台开播。
pub fn parse_open_platform_live_start(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = to_unix_seconds(data.get("timestamp").and_then(value_as_u64)?);
    let origin = data
        .get("room_id")
        .and_then(value_as_u64)
        .unwrap_or(room_id);

    let mut event = base(
        "live",
        format!("{timestamp}:{origin}:live-start"),
        origin,
        timestamp,
    );
    event.content = "开播了".to_string();
    event.extra.initial = Some(true);
    Some(event)
}

/// `LIVE_OPEN_PLATFORM_LIVE_END`：开放平台下播。
pub fn parse_open_platform_live_end(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let timestamp = to_unix_seconds(data.get("timestamp").and_then(value_as_u64)?);
    let origin = data
        .get("room_id")
        .and_then(value_as_u64)
        .unwrap_or(room_id);

    let mut event = base(
        "preparing",
        format!("{timestamp}:{origin}:live-end"),
        origin,
        timestamp,
    );
    event.content = "下播了".to_string();
    Some(event)
}

/// 供测试与调用方复用的勋章解析别名。
pub fn medal_from_object(value: Option<&Value>) -> Option<Medal> {
    parse_object_medal(value)
}
