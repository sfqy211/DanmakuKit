use crate::message::{DanmakuEvent, EventExtra, Medal};
use crate::time::{TimeSource, TimedEvent};
use brotli::Decompressor;
use flate2::read::ZlibDecoder;
use serde_json::Value;
use std::io::Read;

pub const HEADER_SIZE: usize = 16;
pub const OP_HEARTBEAT: u32 = 2;
pub const OP_HEARTBEAT_REPLY: u32 = 3;
pub const OP_SEND_MSG: u32 = 5;
pub const OP_AUTH: u32 = 7;
pub const OP_AUTH_REPLY: u32 = 8;

#[derive(Debug, Clone, Copy)]
pub struct PacketHeader {
    pub pack_len: u32,
    pub header_size: u16,
    pub ver: u16,
    pub operation: u32,
    #[allow(dead_code)]
    pub seq_id: u32,
}

impl PacketHeader {
    pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
        if data.len() < HEADER_SIZE {
            return Err("数据长度不足，无法解析包头".to_string());
        }

        Ok(Self {
            pack_len: u32::from_be_bytes(data[0..4].try_into().map_err(|_| "pack_len 解析失败")?),
            header_size: u16::from_be_bytes(
                data[4..6].try_into().map_err(|_| "header_size 解析失败")?,
            ),
            ver: u16::from_be_bytes(data[6..8].try_into().map_err(|_| "ver 解析失败")?),
            operation: u32::from_be_bytes(
                data[8..12].try_into().map_err(|_| "operation 解析失败")?,
            ),
            seq_id: u32::from_be_bytes(data[12..16].try_into().map_err(|_| "seq_id 解析失败")?),
        })
    }
}

#[derive(Debug, Clone)]
pub enum ParsedPacket {
    AuthReply(Value),
    HeartbeatReply(u32),
    Command(Value),
}

pub fn auth_packet(room_id: u64, uid: u64, buvid: &str, key: &str) -> Result<Vec<u8>, String> {
    let body = serde_json::to_vec(&serde_json::json!({
        "uid": uid,
        "roomid": room_id,
        "protover": 3,
        "platform": "web",
        "type": 2,
        "buvid": buvid,
        "key": key,
    }))
    .map_err(|error| error.to_string())?;

    make_packet(&body, OP_AUTH)
}

pub fn heartbeat_packet() -> Result<Vec<u8>, String> {
    make_packet(b"[object Object]", OP_HEARTBEAT)
}

pub fn decode_packets(data: &[u8]) -> Result<Vec<ParsedPacket>, String> {
    let mut offset = 0usize;
    let mut packets = Vec::new();

    while offset + HEADER_SIZE <= data.len() {
        let header = PacketHeader::from_bytes(&data[offset..offset + HEADER_SIZE])?;
        let packet_len = header.pack_len as usize;
        if packet_len == 0 || offset + packet_len > data.len() {
            break;
        }

        let body_start = offset + header.header_size as usize;
        let body = &data[body_start..offset + packet_len];

        match header.operation {
            OP_HEARTBEAT_REPLY => {
                let popularity = body
                    .get(0..4)
                    .and_then(|chunk| chunk.try_into().ok())
                    .map(u32::from_be_bytes)
                    .unwrap_or_default();
                packets.push(ParsedPacket::HeartbeatReply(popularity));
            }
            OP_AUTH_REPLY => {
                let payload =
                    serde_json::from_slice::<Value>(body).map_err(|error| error.to_string())?;
                packets.push(ParsedPacket::AuthReply(payload));
            }
            OP_SEND_MSG => match header.ver {
                3 => match decompress_brotli(body) {
                    Ok(decompressed) => match decode_packets(&decompressed) {
                        Ok(mut sub) => packets.append(&mut sub),
                        Err(e) => log::warn!("子包解析失败 (brotli ver=3): {e}"),
                    },
                    Err(e) => log::warn!("Brotli 解压失败: {e}"),
                },
                2 => match decompress_zlib(body) {
                    Ok(decompressed) => match decode_packets(&decompressed) {
                        Ok(mut sub) => packets.append(&mut sub),
                        Err(e) => log::warn!("子包解析失败 (zlib ver=2): {e}"),
                    },
                    Err(e) => log::warn!("Zlib 解压失败: {e}"),
                },
                _ => match serde_json::from_slice::<Value>(body) {
                    Ok(payload) => packets.push(ParsedPacket::Command(payload)),
                    Err(e) => log::warn!("JSON 解析失败 (ver={}): {e}", header.ver),
                },
            },
            _ => {}
        }

        offset += packet_len;
    }

    Ok(packets)
}

pub fn parse_danmaku_command(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let cmd = command.get("cmd")?.as_str()?;

    if cmd.starts_with("DANMU_MSG") {
        return parse_text_danmaku(command, room_id);
    }

    if cmd == "SEND_GIFT" {
        return parse_gift_message(command, room_id);
    }

    if cmd == "INTERACT_WORD" {
        return parse_interact_word(command, room_id);
    }

    if cmd == "INTERACT_WORD_V2" {
        return parse_interact_word_v2(command, room_id);
    }

    // JPN 是日语/双语 SC 变体，payload 结构与 SUPER_CHAT_MESSAGE 一致（仅多 message_jpn）
    if cmd == "SUPER_CHAT_MESSAGE" || cmd == "SUPER_CHAT_MESSAGE_JPN" {
        return parse_super_chat(command, room_id);
    }

    if cmd == "SUPER_CHAT_MESSAGE_DELETE" {
        return crate::events::parse_super_chat_delete(command, room_id);
    }

    if cmd == "GUARD_BUY" {
        return parse_guard_buy(command, room_id);
    }

    if cmd == "LIVE" {
        return parse_live_status(command, room_id, "live", "开播了");
    }

    // PREPARING 存在 PREPARINGx 等变体
    if cmd.starts_with("PREPARING") {
        return parse_live_status(command, room_id, "preparing", "下播了");
    }

    // 注意：没有 STOP_LIVE 这个"当前房间下播"命令。
    // STOP_LIVE_ROOM_LIST 是全站下播房间广播（data.room_id_list 列出其他房间），
    // 由 ws_client 单独处理并校验本房间是否在列表内，切勿在此按前缀匹配。

    if cmd.starts_with("LIKE_INFO_V3_CLICK") {
        return parse_like_info_v3_click(command, room_id);
    }

    // ---- 以下为对齐 LAPLACE Chat SDK 补齐的命令 ----
    match cmd {
        "LIKE_INFO_V3_UPDATE" => crate::events::parse_likes_update(command, room_id),
        "ONLINE_RANK_COUNT" => crate::events::parse_online_update(command, room_id),
        "ONLINE_RANK_V2" => crate::events::parse_online_rank_update(command, room_id),
        "ONLINE_RANK_V3" => crate::events::parse_online_rank_update_v3(command, room_id),
        "WATCHED_CHANGE" => crate::events::parse_watched_update(command, room_id),
        "ROOM_REAL_TIME_MESSAGE_UPDATE" => crate::events::parse_room_meta_update(command, room_id),
        "ROOM_CHANGE" => crate::events::parse_room_name_update(command, room_id),
        "ROOM_SILENT_ON" => crate::events::parse_room_mute_on(command, room_id),
        "ROOM_SILENT_OFF" => crate::events::parse_room_mute_off(command, room_id),
        "ROOM_BLOCK_MSG" => crate::events::parse_user_block(command, room_id),
        "WARNING" => crate::events::parse_live_warning(command, room_id),
        "CUT_OFF" => crate::events::parse_live_cutoff(command, room_id),
        // CUT_OFF_V2 带 data.timestamp（服务端 Unix 秒），比老 CUT_OFF 可靠
        "CUT_OFF_V2" => crate::events::parse_live_cutoff_v2(command, room_id),
        "SYSTEM_MSG" => crate::events::parse_system_msg(command, room_id),
        "COMMON_NOTICE_DANMAKU" => crate::events::parse_notice(command, room_id),
        "ENTRY_EFFECT" => crate::events::parse_entry_effect(command, room_id),
        "EFFECT_DANMAKU_MSG" => crate::events::parse_effect_danmaku(command, room_id),
        "USER_VIRTUAL_MVP" => crate::events::parse_mvp(command, room_id),
        "room_admin_entrance" => crate::events::parse_mod_assign(command, room_id),
        "ROOM_ADMIN_REVOKE" => crate::events::parse_mod_revoke(command, room_id),
        "ROOM_ADMINS" => crate::events::parse_mod_list(command, room_id),
        "RECALL_DANMU_MSG" => crate::events::parse_recall_danmaku(command, room_id),
        "ANCHOR_LOT_START" => crate::events::parse_lottery_start(command, room_id),
        "ANCHOR_LOT_AWARD" => crate::events::parse_lottery_result(command, room_id),
        "POPULARITY_RED_POCKET_START" | "POPULARITY_RED_POCKET_V2_START" => {
            crate::events::parse_red_envelope_start(command, room_id)
        }
        "POPULARITY_RED_POCKET_WINNER_LIST" | "POPULARITY_RED_POCKET_V2_WINNER_LIST" => {
            crate::events::parse_red_envelope_result(command, room_id)
        }
        // 开放平台事件
        "LIVE_OPEN_PLATFORM_DM" => crate::events::parse_open_platform_message(command, room_id),
        "LIVE_OPEN_PLATFORM_SEND_GIFT" => crate::events::parse_open_platform_gift(command, room_id),
        "LIVE_OPEN_PLATFORM_SUPER_CHAT" => {
            crate::events::parse_open_platform_super_chat(command, room_id)
        }
        "LIVE_OPEN_PLATFORM_LIKE" => crate::events::parse_open_platform_like(command, room_id),
        "LIVE_OPEN_PLATFORM_LIVE_ROOM_ENTER" => {
            crate::events::parse_open_platform_interaction(command, room_id)
        }
        "LIVE_OPEN_PLATFORM_GUARD" => crate::events::parse_open_platform_guard(command, room_id),
        "LIVE_OPEN_PLATFORM_LIVE_START" => {
            crate::events::parse_open_platform_live_start(command, room_id)
        }
        "LIVE_OPEN_PLATFORM_LIVE_END" => {
            crate::events::parse_open_platform_live_end(command, room_id)
        }
        _ => None,
    }
}

/// 开播/下播标记的解析结果，带时间来源。
pub struct LiveStatusParse {
    pub event: DanmakuEvent,
    pub source: TimeSource,
}

/// 开播/下播标记：`LIVE` 根级带 `live_time`（unix 秒）；`PREPARING` 的官方类型
/// 定义只写了 `cmd`/`roomid`，但实际下发的报文还带 `send_time`（服务端发送时间，
/// unix 毫秒）。两者都可能缺失，此时退回本机时钟并标记为不可归档。
///
/// 开播/下播系统行构造（ws_client 处理 STOP_LIVE_ROOM_LIST 时复用）
pub fn parse_live_status(
    command: &Value,
    room_id: u64,
    event_type: &str,
    content: &str,
) -> Option<DanmakuEvent> {
    parse_live_status_timed(command, room_id, event_type, content).map(|parsed| parsed.event)
}

/// 同 [`parse_live_status`]，但把时间来源一并返回。
///
/// 归档路径必须用这个版本：`PREPARING` 缺 `send_time` 时不能拿本机时钟冒充
/// 服务端时间——各节点时区与时钟同步都不可控，多节点会得到不同时间。
pub fn parse_live_status_timed(
    command: &Value,
    room_id: u64,
    event_type: &str,
    content: &str,
) -> Option<LiveStatusParse> {
    let (timestamp, source) = match event_type {
        // 文档规定 live_time 在根级（unix 秒）；过一遍归一化是幂等的，防上游改单位
        "live" => match command
            .get("live_time")
            .and_then(value_as_u64)
            .map(to_unix_seconds)
            .filter(|value| *value > 0)
        {
            Some(ts) => (ts, TimeSource::Server),
            None => (system_unix_now(), TimeSource::LocalFallback),
        },
        // send_time 是服务器发送时间，按毫秒下发
        _ => match command
            .get("send_time")
            .and_then(value_as_u64)
            .map(to_unix_seconds)
            .filter(|value| *value > 0)
        {
            Some(ts) => (ts, TimeSource::Server),
            None => (system_unix_now(), TimeSource::LocalFallback),
        },
    };

    Some(LiveStatusParse {
        event: DanmakuEvent {
            // 用 {type}-{room}-{timestamp} 生成：同一场开播事件在各节点上会得到
            // 相同 id，云端才能去重。不再拼接本机纳秒。
            id: format!("{event_type}-{room_id}-{timestamp}"),
            room_id,
            event_type: event_type.to_string(),
            username: String::new(),
            content: content.to_string(),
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
        },
        source,
    })
}

pub(crate) fn system_unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn parse_text_danmaku(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let info = command.get("info")?.as_array()?;
    let content = info.get(1)?.as_str()?.to_string();
    let user_info = info.get(2)?.as_array()?;
    let basic = info.first()?.as_array()?;

    // v2 格式：用户信息在 basic[15].user 中
    let user_v2 = basic
        .get(15)
        .and_then(Value::as_object)
        .and_then(|mode_info| mode_info.get("user"))
        .and_then(Value::as_object);

    // uid：优先从 v2 格式获取，fallback 到旧格式 info[2][0]
    let uid = user_v2
        .and_then(|user| user.get("uid"))
        .and_then(value_as_u64)
        .or_else(|| user_info.first().and_then(value_as_u64))
        .unwrap_or(0);

    // username：优先从 v2 格式获取，fallback 到旧格式 info[2][1]
    let username = user_v2
        .and_then(|user| user.get("base"))
        .and_then(Value::as_object)
        .and_then(|base| base.get("name"))
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .or_else(|| {
            user_info
                .get(1)
                .and_then(Value::as_str)
                .map(ToString::to_string)
        })
        .unwrap_or_default();

    // info[0][4] 是毫秒时间戳（文档与抓包一致，如 1723979200649），
    // 而事件契约里的 timestamp 一律是秒。id 保留毫秒原值，
    // 否则同一秒内的多条弹幕会撞 id（前端虚拟滚动 getItemKey 要求唯一）。
    let raw_timestamp = basic
        .get(4)
        .and_then(value_as_u64)
        .filter(|&value| value > 0)
        // 极低概率缺少 info[0][4]，退化到根级 send_time（同样按毫秒下发）
        .or_else(|| command.get("send_time").and_then(value_as_u64))
        .unwrap_or(0);
    let timestamp = match to_unix_seconds(raw_timestamp) {
        0 => system_unix_now(),
        seconds => seconds,
    };
    // 解析 extra 字段（包含 id_str、@回复、表情等信息）。
    // 放在 id 生成之前：真实弹幕 id 在 extra.id_str 里，而 basic[5] 并非 dmid。
    let extra: Option<Value> = basic
        .get(15)
        .and_then(|value| value.get("extra"))
        .and_then(Value::as_str)
        .and_then(|value| serde_json::from_str::<Value>(value).ok());
    // 真实弹幕唯一 id。`info[0][5]` 在抓包里是 `unknown`，同一个值会被多条
    // 不同弹幕复用（实测 30 秒内撞车 8 次），不能当 id；`extra.id_str` 才是
    // B 站下发的 dmid，登录连接必给。两者都缺时退化为毫秒时间戳。
    let id = extra
        .as_ref()
        .and_then(|e| e.get("id_str"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
        .or_else(|| {
            basic
                .get(5)
                .and_then(value_as_u64)
                .filter(|value| *value > 0)
                .map(|value| value.to_string())
        })
        .unwrap_or_else(|| raw_timestamp.to_string());
    let color = basic.get(3).and_then(value_as_u64).unwrap_or(16_777_215) as u32;
    let dm_type = basic.get(12).and_then(value_as_u64).unwrap_or(0) as u8;
    let is_admin = user_info.get(2).and_then(value_as_u64).unwrap_or(0) == 1;
    let guard_level = info.get(7).and_then(value_as_u64).unwrap_or(0) as u8;
    // info[4] = [user_level, ?, user_level_border, ?, current_rank, ...]
    let user_level = info
        .get(4)
        .and_then(Value::as_array)
        .and_then(|level| level.first())
        .and_then(value_as_u64);

    // 气泡聊天皮肤：info[0][10] 是气泡样式 ID（0 = 无气泡），
    // info[0][11] 是三段渐变配色 `#RRGGBBAA,#RRGGBBAA,#RRGGBBAA`（起/止/边框），
    // info[0][17] 是 v2 样式 ID。三者随弹幕一起下发，无需额外请求。
    let bubble_color = basic
        .get(11)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(ToString::to_string);

    // 优先从 v2 格式解析勋章（basic[15].user.medal），fallback 到旧数组格式（info[3]）
    let medal = user_v2
        .and_then(|user| user.get("medal"))
        .and_then(|m| parse_object_medal(Some(m)))
        .or_else(|| parse_array_medal(info.get(3)));
    // info[16] = [wealth_level, ...] 荣耀等级
    let wealth_level = info
        .get(16)
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(value_as_u64);
    let emots = extra
        .as_ref()
        .and_then(|e| e.get("emots").cloned())
        .filter(Value::is_object);
    let emoticon_options = basic.get(13).and_then(|value| {
        if value.is_object() {
            Some(value.clone())
        } else {
            value
                .as_str()
                .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
                .filter(Value::is_object)
        }
    });

    let avatar = user_v2
        .and_then(|user| user.get("base"))
        .and_then(Value::as_object)
        .and_then(|base| base.get("face"))
        .and_then(Value::as_str)
        .map(ToString::to_string);

    // @回复信息
    let reply_uid = extra
        .as_ref()
        .and_then(|e| e.get("reply_mid"))
        .and_then(value_as_u64)
        .filter(|&v| v > 0);
    let reply_username = extra
        .as_ref()
        .and_then(|e| e.get("reply_uname"))
        .and_then(Value::as_str)
        .map(ToString::to_string);

    // ---- 与 LAPLACE Chat SDK 对齐的补充字段 ----
    // 用户类型：0 普通 / 1 房管 / 100 主播（主播需调用方传入当前主播 uid 才能判定，
    // 这里只能给出 0 或 1）
    let user_type = Some(if is_admin { 1 } else { 0 });
    // 自动弹幕标识（0 普通 / 2 红包）；与 info[0][12] 的 dm_type 不是同一字段
    let send_type = basic.get(9).and_then(value_as_u64).map(|value| value as u8);
    // 举报用弹幕签名
    let sign = basic
        .get(9)
        .and_then(|value| value.get("ct"))
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let id_str = extra
        .as_ref()
        .and_then(|e| e.get("id_str"))
        .and_then(Value::as_str)
        .map(ToString::to_string);
    // 跨房弹幕才输出该字段，普通弹幕不带这个键，避免每条消息多一个 false
    let is_mirror = (cmd_is_mirror(command)
        || extra
            .as_ref()
            .and_then(|e| e.get("is_mirror"))
            .and_then(Value::as_bool)
            .unwrap_or(false))
    .then_some(true);
    let name_color = user_info
        .get(7)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(ToString::to_string);
    let guard_leader = user_v2
        .and_then(|user| user.get("guard_leader"))
        .and_then(|leader| leader.get("is_guard_leader"))
        .and_then(Value::as_bool);
    let bmotes = extra
        .as_ref()
        .and_then(|e| e.get("emots"))
        .filter(|value| value.as_object().is_some_and(|map| !map.is_empty()))
        .map(|emots| {
            let mut mapped = serde_json::Map::new();
            if let Some(items) = emots.as_object() {
                for (key, item) in items {
                    let Some(item) = item.as_object() else {
                        continue;
                    };
                    mapped.insert(
                        key.clone(),
                        serde_json::json!({
                            "url": crate::util::enforce_https(
                                item.get("url").and_then(Value::as_str)
                            ),
                            "width": item.get("width").cloned().unwrap_or(Value::Null),
                            "height": item.get("height").cloned().unwrap_or(Value::Null),
                        }),
                    );
                }
            }
            Value::Object(mapped)
        });
    let user_lvl = user_level.map(|level| level as u32);

    let extra_fields = EventExtra {
        id_str,
        sign,
        send_type,
        user_type,
        user_lvl,
        guard_leader,
        is_mirror,
        name_color,
        bmotes,
        ..EventExtra::default()
    };

    Some(DanmakuEvent {
        id,
        room_id,
        event_type: "danmaku".to_string(),
        username,
        content,
        content_trans: None,
        timestamp,
        avatar,
        medal,
        wealth_level,
        uid,
        color,
        guard_level,
        is_admin,
        dm_type,
        price: None,
        gift_name: None,
        count: None,
        background_color: None,
        background_bottom_color: None,
        background_price_color: None,
        message_font_color: None,
        background_image: None,
        emots,
        emoticon_options,
        reply_uid,
        reply_username,
        contribution_rank: None,
        bubble_color,
        extra: extra_fields,
    })
}

fn cmd_is_mirror(command: &Value) -> bool {
    command
        .get("cmd")
        .and_then(Value::as_str)
        .is_some_and(|cmd| cmd == "DANMU_MSG_MIRROR")
}

fn parse_gift_message(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let username = data.get("uname")?.as_str()?.to_string();
    let uid = data.get("uid").and_then(value_as_u64).unwrap_or(0);
    let gift_name = data.get("giftName")?.as_str()?.to_string();
    let count = data.get("num").and_then(value_as_u64).unwrap_or(1) as u32;
    let action = data.get("action").and_then(Value::as_str).unwrap_or("送出");
    let timestamp = to_unix_seconds(data.get("timestamp").and_then(value_as_u64).unwrap_or(0));
    let id = data
        .get("rnd")
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .or_else(|| {
            data.get("tid")
                .and_then(Value::as_str)
                .map(ToString::to_string)
        })
        .unwrap_or_else(|| format!("gift-{room_id}-{uid}-{timestamp}"));

    Some(DanmakuEvent {
        id,
        room_id,
        event_type: "gift".to_string(),
        username,
        content: format!("{action}了 {gift_name} ×{count}"),
        content_trans: None,
        timestamp,
        avatar: data
            .get("face")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        medal: parse_object_medal(data.get("medal_info")),
        wealth_level: None,
        uid,
        color: 16_777_215,
        guard_level: data.get("guard_level").and_then(value_as_u64).unwrap_or(0) as u8,
        is_admin: false,
        dm_type: 0,
        price: data
            .get("price")
            .and_then(value_as_u64)
            .map(|value| value as u32),
        gift_name: Some(gift_name),
        count: Some(count),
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
        extra: parse_gift_extra(data),
    })
}

/// 礼物的补充字段（票源、接收方、盲盒、图标等）。
fn parse_gift_extra(data: &Value) -> EventExtra {
    let unit_price = data.get("price").and_then(value_as_u64).unwrap_or(0);
    let count = data.get("num").and_then(value_as_u64).unwrap_or(1);
    EventExtra {
        coin_type: data
            .get("coin_type")
            .and_then(Value::as_str)
            .map(str::to_string),
        gift_action: data
            .get("action")
            .and_then(Value::as_str)
            .map(str::to_string),
        gift_icon: data
            .get("gift_info")
            .and_then(|info| {
                info.get("webp")
                    .or_else(|| info.get("gif"))
                    .or_else(|| info.get("img_basic"))
            })
            .and_then(Value::as_str)
            .filter(|url| !url.is_empty())
            .map(str::to_string),
        gift_remain: data
            .get("remain")
            .and_then(value_as_u64)
            .map(|value| value as u32),
        biz_source: data
            .get("biz_source")
            .and_then(Value::as_str)
            .map(str::to_string),
        receiver: data.get("receive_user_info").map(|receiver| {
            let mut object = receiver.clone();
            if let Some(map) = object.as_object_mut() {
                map.insert(
                    "master".into(),
                    data.get("send_master").cloned().unwrap_or(Value::Null),
                );
            }
            object
        }),
        blind_gift: data.get("blind_gift").cloned(),
        duration: Some(crate::util::duration_by_price(
            (unit_price * count) as f64 / 1000.0,
        )),
        price_normalized: Some((unit_price * count) as f64 / 1000.0),
        ..EventExtra::default()
    }
}

/// 解析一条命令 → 事件列表。绝大多数命令产出 0 或 1 条事件；
/// SEND_GIFT_V2 一条消息可携带多件礼物，逐件产出。
/// 解析并标注时间来源，只返回可归档的事件。
///
/// 这是 Recorder → API 这条链路的唯一入口。与 [`parse_danmaku_events`] 的区别：
///
/// 1. 只保留 [`crate::archive::SERVER_TIMED_EVENTS`] 里的事件类型；
/// 2. 每条结果带 [`TimeSource`]，缺服务端时间的标为 `LocalFallback`，
///    由调用方决定借用邻近时间（见 [`crate::time::borrow_time`]）还是丢弃。
///
/// 客户端展示仍用 [`parse_danmaku_events`]，那里允许本机兜底，否则缺时间的
/// 消息会直接从界面上消失。
pub fn parse_timed_events(command: &Value, room_id: u64) -> Vec<TimedEvent> {
    crate::archive::timed_events_for(command, room_id)
}

pub fn parse_danmaku_events(command: &Value, room_id: u64) -> Vec<DanmakuEvent> {
    if command.get("cmd").and_then(Value::as_str) == Some("SEND_GIFT_V2") {
        return parse_gift_message_v2(command, room_id);
    }
    parse_danmaku_command(command, room_id)
        .into_iter()
        .collect()
}

/// SEND_GIFT_V2：B 站迁移后的礼物消息，payload 为 data.pb 的 base64 protobuf
/// （不再是明文 JSON 字段）。字段定义来自社区逆向，参考 JLiverTool 与
/// sjh8130/bili_danmaku 的 SEND_GIFT_V2.proto：
/// root{1:uid, 2:uname, 3:face, 8:medal_info, 10:repeated gift_item}，
/// gift_item{1:gift_id, 2:gift_name, 3:num, 5:price, 10:timestamp, 18:action}。
fn parse_gift_message_v2(command: &Value, room_id: u64) -> Vec<DanmakuEvent> {
    use base64::Engine as _;

    let Some(pb_b64) = command
        .get("data")
        .and_then(|data| data.get("pb"))
        .and_then(Value::as_str)
    else {
        log::warn!("SEND_GIFT_V2 缺少 data.pb，已忽略");
        return Vec::new();
    };
    let pb_bytes = match base64::engine::general_purpose::STANDARD.decode(pb_b64) {
        Ok(bytes) => bytes,
        Err(e) => {
            log::warn!("SEND_GIFT_V2 base64 解码失败: {e}");
            return Vec::new();
        }
    };
    let root = match crate::pb::decode_message(&pb_bytes) {
        Ok(root) => root,
        Err(e) => {
            log::warn!("SEND_GIFT_V2 protobuf 解码失败: {e}");
            return Vec::new();
        }
    };

    let uid = root.get_u64(1).unwrap_or(0);
    let Some(username) = root.get_str(2) else {
        log::warn!("SEND_GIFT_V2 缺少 uname (field 2)，已忽略");
        return Vec::new();
    };
    let username = username.to_string();
    let avatar = root.get_str(3).map(str::to_string);
    let medal_message = root.get_message(8);
    let medal = medal_message.as_ref().and_then(|medal| {
        let name = medal.get_str(6).unwrap_or_default().to_string();
        (!name.trim().is_empty()).then_some(Medal {
            name,
            level: medal.get_u64(5).unwrap_or_default(),
            // V2 payload 无 is_lighted 字段，佩戴中的勋章按点亮处理
            is_light: 1,
        })
    });
    let guard_level = medal_message
        .as_ref()
        .and_then(|medal| medal.get_u64(12))
        .unwrap_or(0) as u8;

    root.get_messages(10)
        .into_iter()
        .map(|item| {
            let gift_name = item.get_str(2).unwrap_or("未知礼物").to_string();
            let count = item.get_u64(3).unwrap_or(1) as u32;
            let action = item.get_str(18).unwrap_or("投喂");
            DanmakuEvent {
                id: uuid::Uuid::new_v4().to_string(),
                room_id,
                event_type: "gift".to_string(),
                username: username.clone(),
                content: format!("{action}了 {gift_name} ×{count}"),
                content_trans: None,
                timestamp: to_unix_seconds(item.get_i64(10).unwrap_or_default().max(0) as u64),
                avatar: avatar.clone(),
                medal: medal.clone(),
                wealth_level: None,
                uid,
                color: 16_777_215,
                guard_level,
                is_admin: false,
                dm_type: 0,
                price: item.get_u64(5).map(|value| value as u32),
                gift_name: Some(gift_name),
                count: Some(count),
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
        })
        .collect()
}

fn parse_interact_word(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let uinfo = data.get("uinfo");
    let base = uinfo.and_then(|value| value.get("base"));
    let username = base
        .and_then(|value| value.get("name"))
        .and_then(Value::as_str)
        .or_else(|| data.get("uname").and_then(Value::as_str))?
        .to_string();
    let uid = uinfo
        .and_then(|value| value.get("uid"))
        .and_then(value_as_u64)
        .or_else(|| data.get("uid").and_then(value_as_u64))
        .unwrap_or(0);
    let timestamp = to_unix_seconds(data.get("timestamp").and_then(value_as_u64).unwrap_or(0));
    let msg_type = data.get("msg_type").and_then(value_as_u64).unwrap_or(1);
    if msg_type == 6 {
        return None;
    }
    let content = match msg_type {
        1 => "进入了直播间",
        2 => "关注了主播",
        3 => "分享了直播间",
        4 => "特别关注了主播",
        5 => "和主播互相关注了",
        _ => "触发了互动消息",
    }
    .to_string();

    Some(DanmakuEvent {
        id: format!("interact-{room_id}-{uid}-{timestamp}"),
        room_id,
        event_type: "entry".to_string(),
        username,
        content,
        content_trans: None,
        timestamp,
        avatar: base
            .and_then(|value| value.get("face"))
            .and_then(Value::as_str)
            .map(ToString::to_string),
        medal: parse_object_medal(data.get("fans_medal")),
        wealth_level: None,
        uid,
        color: 16_777_215,
        guard_level: data
            .get("fans_medal")
            .and_then(|value| value.get("guard_level"))
            .and_then(value_as_u64)
            .unwrap_or(0) as u8,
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
    })
}

/// 最小化 protobuf wire format 读取器，仅支持 INTERACT_WORD_V2 所需的字段
struct PbReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> PbReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn read_varint(&mut self) -> Option<u64> {
        let saved_pos = self.pos;
        let mut result = 0u64;
        let mut shift = 0;
        loop {
            if self.pos >= self.data.len() {
                self.pos = saved_pos; // 恢复位置，避免后续解析错位
                return None;
            }
            let byte = self.data[self.pos];
            self.pos += 1;
            result |= ((byte & 0x7F) as u64) << shift;
            if byte & 0x80 == 0 {
                return Some(result);
            }
            shift += 7;
            if shift >= 64 {
                self.pos = saved_pos;
                return None; // varint 过长，防止溢出
            }
        }
    }

    fn read_bytes(&mut self) -> Option<&'a [u8]> {
        let saved_pos = self.pos;
        let len = self.read_varint()? as usize;
        if self.pos + len > self.data.len() {
            self.pos = saved_pos;
            return None;
        }
        let slice = &self.data[self.pos..self.pos + len];
        self.pos += len;
        Some(slice)
    }

    fn skip_field(&mut self, wire_type: u64) -> Option<()> {
        match wire_type {
            0 => {
                self.read_varint()?;
                Some(())
            }
            1 => {
                if self.pos + 8 > self.data.len() {
                    return None;
                }
                self.pos += 8;
                Some(())
            }
            2 => {
                self.read_bytes()?;
                Some(())
            }
            5 => {
                if self.pos + 4 > self.data.len() {
                    return None;
                }
                self.pos += 4;
                Some(())
            }
            _ => None,
        }
    }
}

/// 解析 INTERACT_WORD_V2 的 protobuf 数据
/// 字段编号（来自 bilibili-API-collect）：
///   1=uid(varint), 2=uname(string), 5=msg_type(varint), 7=timestamp(varint),
///   9=fans_medal_info(bytes, 嵌套消息，2=medal_level, 3=medal_name, 8=is_lighted, 9=guard_level)
fn parse_interact_word_v2(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    use base64::Engine;
    let pb_b64 = command.get("data")?.get("pb")?.as_str()?;
    let pb_bytes = base64::engine::general_purpose::STANDARD
        .decode(pb_b64)
        .ok()?;
    let mut reader = PbReader::new(&pb_bytes);

    let mut uid: u64 = 0;
    let mut uname = String::new();
    let mut msg_type: u64 = 1;
    let mut timestamp: u64 = 0;
    let mut timestamp_ms: u64 = 0;
    let mut guard_level: u8 = 0;
    let mut medal = None;

    while reader.pos < reader.data.len() {
        let Some(tag) = reader.read_varint() else {
            break;
        };
        let field_number = tag >> 3;
        let wire_type = tag & 0x7;

        match field_number {
            1 => {
                if wire_type == 0 {
                    if let Some(v) = reader.read_varint() {
                        uid = v;
                    }
                } else if reader.skip_field(wire_type).is_none() {
                    break;
                }
            }
            2 => {
                if wire_type == 2 {
                    if let Some(bytes) = reader.read_bytes() {
                        uname = String::from_utf8_lossy(bytes).to_string();
                    }
                } else if reader.skip_field(wire_type).is_none() {
                    break;
                }
            }
            5 => {
                if wire_type == 0 {
                    if let Some(v) = reader.read_varint() {
                        msg_type = v;
                    }
                } else if reader.skip_field(wire_type).is_none() {
                    break;
                }
            }
            7 => {
                if wire_type == 0 {
                    if let Some(v) = reader.read_varint() {
                        timestamp = v;
                    }
                } else if reader.skip_field(wire_type).is_none() {
                    break;
                }
            }
            8 => {
                // timestamp_ms：毫秒时间戳，跨节点稳定，用于生成唯一 id
                if wire_type == 0 {
                    if let Some(v) = reader.read_varint() {
                        timestamp_ms = v;
                    }
                } else if reader.skip_field(wire_type).is_none() {
                    break;
                }
            }
            9 => {
                // fans_medal_info 嵌套消息
                if wire_type == 2 {
                    if let Some(medal_data) = reader.read_bytes() {
                        let (m, gl) = parse_pb_fans_medal(medal_data);
                        medal = m;
                        guard_level = gl;
                    }
                } else if reader.skip_field(wire_type).is_none() {
                    break;
                }
            }
            _ => {
                if reader.skip_field(wire_type).is_none() {
                    break;
                }
            }
        }
    }

    if uname.is_empty() {
        return None;
    }
    // 秒级字段缺失时用毫秒字段兜底；两者都没有说明 payload 不完整，丢弃。
    let timestamp = if timestamp > 0 {
        to_unix_seconds(timestamp)
    } else {
        to_unix_seconds(timestamp_ms)
    };
    if timestamp == 0 {
        log::warn!("INTERACT_WORD_V2 缺少时间戳，已忽略");
        return None;
    }
    if msg_type == 6 {
        return None;
    }
    let content = match msg_type {
        1 => "进入了直播间",
        2 => "关注了主播",
        3 => "分享了直播间",
        4 => "特别关注了主播",
        5 => "和主播互相关注了",
        _ => "触发了互动消息",
    }
    .to_string();

    // 匿名连接下 B 站不下发 uid（用户名也被打码成 `0***`），此时只能用
    // 毫秒时间戳区分同秒内的多条进场。有 uid 时保持原有格式。
    let id = if uid > 0 {
        format!("interact-{room_id}-{uid}-{timestamp}")
    } else if timestamp_ms > 0 {
        format!("interact-{room_id}-{timestamp_ms}")
    } else {
        format!("interact-{room_id}-{timestamp}")
    };

    Some(DanmakuEvent {
        id,
        room_id,
        event_type: "entry".to_string(),
        username: uname,
        content,
        content_trans: None,
        timestamp,
        avatar: None,
        medal,
        wealth_level: None,
        uid,
        color: 16_777_215,
        guard_level,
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
    })
}

/// 解析 INTERACT_WORD_V2 中 fans_medal_info 的 protobuf 嵌套消息
/// 返回 (Medal, guard_level)
fn parse_pb_fans_medal(data: &[u8]) -> (Option<Medal>, u8) {
    let mut reader = PbReader::new(data);
    let mut name = String::new();
    let mut level: u64 = 0;
    let mut is_light: u8 = 0;
    let mut guard_level: u8 = 0;

    while reader.pos < reader.data.len() {
        let tag = reader.read_varint();
        let Some(tag) = tag else { break };
        let field_number = tag >> 3;
        let wire_type = tag & 0x7;

        match field_number {
            2 => {
                if wire_type == 0 {
                    if let Some(v) = reader.read_varint() {
                        level = v;
                    }
                } else {
                    reader.skip_field(wire_type);
                }
            }
            3 => {
                if wire_type == 2 {
                    if let Some(bytes) = reader.read_bytes() {
                        name = String::from_utf8_lossy(bytes).to_string();
                    }
                } else {
                    reader.skip_field(wire_type);
                }
            }
            8 => {
                if wire_type == 0 {
                    if let Some(v) = reader.read_varint() {
                        is_light = v as u8;
                    }
                } else {
                    reader.skip_field(wire_type);
                }
            }
            9 => {
                if wire_type == 0 {
                    if let Some(v) = reader.read_varint() {
                        guard_level = v as u8;
                    }
                } else {
                    reader.skip_field(wire_type);
                }
            }
            _ => {
                reader.skip_field(wire_type);
            }
        }
    }

    let medal = if !name.is_empty() || level > 0 {
        Some(Medal {
            name,
            level,
            is_light,
        })
    } else {
        None
    };
    (medal, guard_level)
}

fn parse_super_chat(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    // 硬性字段缺失整条丢弃时必须留痕：协议若迁移字段名（如 user_info → uinfo，
    // 已有 INTERACT_WORD_V2 / SEND_GIFT_V2 先例），无日志将表现为"SC 全部不显示"且无从排查
    let Some(data) = command.get("data") else {
        log::warn!("SC(room={room_id}) 缺少 data 字段，整条丢弃");
        return None;
    };
    let Some(user_info) = data.get("user_info") else {
        log::warn!("SC(room={room_id}) 缺少 data.user_info 字段，整条丢弃");
        return None;
    };
    let gift = data.get("gift");
    let Some(username) = user_info.get("uname").and_then(Value::as_str) else {
        log::warn!("SC(room={room_id}) 缺少 user_info.uname 字段，整条丢弃");
        return None;
    };
    let username = username.to_string();
    let uid = data.get("uid").and_then(value_as_u64).unwrap_or(0);
    let Some(content) = data.get("message").and_then(Value::as_str) else {
        log::warn!("SC(room={room_id}) 缺少 data.message 字段，整条丢弃");
        return None;
    };
    let content = content.to_string();
    let timestamp = to_unix_seconds(data.get("start_time").and_then(value_as_u64).unwrap_or(0));
    let price = data.get("price").and_then(value_as_u64);
    // id 在两种下发里可能是数字也可能是数字字符串（JPN 样本即字符串）。
    // 统一归一化，否则同一笔 SC 的两种下发会拿到不同 id，去重失效。
    // 兜底 id 带上价格：同一用户同一秒内发两笔不同金额的 SC 不应互相吞掉。
    let id = data
        .get("id")
        .and_then(value_as_id_string)
        .unwrap_or_else(|| format!("sc-{room_id}-{uid}-{timestamp}-{}", price.unwrap_or(0)));

    // 译文只在 SC 开启「同步翻译」时展示：普通 SC 以 trans_mark 为准
    // （0 = 未翻译，1 = 有翻译），开启时 message_trans 为译文。
    // 注意：部分直播间会对每笔 SC 另发 SUPER_CHAT_MESSAGE_JPN，其 message_jpn 是
    // 平台自动生成的日语机翻（同 id 的普通消息 trans_mark=0、message_trans 为空，
    // JPN 载荷通常也不带 trans_mark）。因此 JPN 的 message_jpn 只有在显式带
    // trans_mark=1 时才算译文；缺少 trans_mark 的 JPN 载荷不再展示 message_jpn。
    let cmd = command.get("cmd").and_then(Value::as_str).unwrap_or_default();
    let trans_mark = data.get("trans_mark").and_then(value_as_u64);
    let translation = |key: &str| {
        data.get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(ToString::to_string)
    };
    let content_trans = match trans_mark {
        Some(0) => None,
        Some(_) => ["message_trans", "message_jpn"]
            .iter()
            .find_map(|key| translation(key)),
        // 缺少 trans_mark 的旧普通载荷：仍按 message_trans 非空判断
        None if cmd != "SUPER_CHAT_MESSAGE_JPN" => translation("message_trans"),
        None => None,
    };

    Some(DanmakuEvent {
        id,
        room_id,
        event_type: "superChat".to_string(),
        username,
        content,
        content_trans,
        timestamp,
        avatar: user_info
            .get("face")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        medal: parse_object_medal(data.get("medal_info")),
        wealth_level: None,
        uid,
        color: 16_777_215,
        guard_level: user_info
            .get("guard_level")
            .and_then(value_as_u64)
            .unwrap_or(0) as u8,
        is_admin: false,
        dm_type: 0,
        price: price.map(|value| value as u32),
        gift_name: gift
            .and_then(|value| value.get("gift_name"))
            .and_then(Value::as_str)
            .map(ToString::to_string)
            .or_else(|| Some("醒目留言".to_string())),
        count: gift
            .and_then(|value| value.get("num"))
            .and_then(value_as_u64)
            .map(|value| value as u32),
        background_color: data
            .get("background_color")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        background_bottom_color: data
            .get("background_bottom_color")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        background_price_color: data
            .get("background_price_color")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        message_font_color: data
            .get("message_font_color")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        background_image: data
            .get("background_image")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        emots: None,
        emoticon_options: None,
        reply_uid: None,
        reply_username: None,
        contribution_rank: None,
        bubble_color: None,
        extra: EventExtra {
            sc_id: data.get("id").and_then(value_as_u64),
            sc_name: gift
                .and_then(|value| value.get("gift_name"))
                .and_then(Value::as_str)
                .map(ToString::to_string)
                .or_else(|| Some("醒目留言".to_string())),
            sc_amount: gift
                .and_then(|value| value.get("num"))
                .and_then(value_as_u64)
                .map(|value| value as u32),
            deleted: Some(false),
            rate: data
                .get("rate")
                .and_then(value_as_u64)
                .map(|value| value as u32),
            token: data
                .get("token")
                .and_then(Value::as_str)
                .map(str::to_string),
            trans_mark: data
                .get("trans_mark")
                .and_then(value_as_u64)
                .map(|value| value as u32),
            is_audited: data
                .get("is_send_audit")
                .and_then(value_as_u64)
                .map(|value| value as u32),
            avatar_frame: user_info
                .get("face_frame")
                .and_then(Value::as_str)
                .filter(|frame| !frame.is_empty())
                .map(ToString::to_string),
            price_normalized: price.map(|value| value as f64),
            duration: data.get("time").and_then(value_as_u64),
            ..EventExtra::default()
        },
    })
}

fn parse_guard_buy(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let username = data
        .get("username")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let uid = data.get("uid").and_then(value_as_u64).unwrap_or(0);
    let guard_level = data.get("guard_level").and_then(value_as_u64).unwrap_or(0) as u8;
    let gift_name = data
        .get("gift_name")
        .and_then(Value::as_str)
        .unwrap_or("舰长")
        .to_string();
    let count = data.get("num").and_then(value_as_u64).unwrap_or(1) as u32;
    let price = data.get("price").and_then(value_as_u64).map(|v| v as u32);
    let timestamp = to_unix_seconds(
        data.get("start_time")
            .and_then(value_as_u64)
            .or_else(|| data.get("end_time").and_then(value_as_u64))
            .unwrap_or(0),
    );
    let id = format!("guard-{room_id}-{uid}-{timestamp}");

    Some(DanmakuEvent {
        id,
        room_id,
        event_type: "guard".to_string(),
        username,
        content: format!("开通了 {gift_name} ×{count}"),
        content_trans: None,
        timestamp,
        avatar: None,
        medal: None,
        wealth_level: None,
        uid,
        color: 16_777_215,
        guard_level,
        is_admin: false,
        dm_type: 0,
        price,
        gift_name: Some(gift_name.clone()),
        count: Some(count),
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
        extra: EventExtra {
            toast_type: Some(u32::from(guard_level)),
            toast_amount: Some(count),
            toast_amount_unit: data.get("unit").and_then(Value::as_str).map(str::to_string),
            toast_name: Some(gift_name.clone()),
            toast_total_count: data
                .get("target_guard_count")
                .and_then(value_as_u64)
                .map(|value| value as u32),
            toast_id: data
                .get("gift_id")
                .and_then(value_as_u64)
                .map(|value| value as u32),
            effect_id: data
                .get("room_effect_id")
                .and_then(value_as_u64)
                .map(|value| value as u32),
            price_normalized: price.map(|value| value as f64 / 1000.0),
            duration: price.map(|value| crate::util::duration_by_price(value as f64 / 1000.0)),
            ..EventExtra::default()
        },
    })
}

fn parse_like_info_v3_click(command: &Value, room_id: u64) -> Option<DanmakuEvent> {
    let data = command.get("data")?;
    let uid = data.get("uid").and_then(value_as_u64).unwrap_or(0);
    let username = data.get("uname").and_then(Value::as_str)?.to_string();
    // `LIKE_INFO_V3_CLICK` 的 data 里通常没有时间字段，回退到根级 send_time
    // （仅登录连接下发）。两者都没有时丢弃——时间未知的事件无法排进归档。
    let timestamp = data
        .get("timestamp")
        .and_then(value_as_u64)
        .or_else(|| command.get("send_time").and_then(value_as_u64))
        .map(to_unix_seconds)
        .unwrap_or(0);
    if timestamp == 0 {
        return None;
    }
    let click_time = data.get("click_time").and_then(value_as_u64).unwrap_or(1) as u32;

    let content = data
        .get("like_text")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("为主播点赞了")
        .chars()
        .take(50)
        .collect::<String>();

    Some(DanmakuEvent {
        id: format!("like-{room_id}-{uid}-{timestamp}"),
        room_id,
        event_type: "like".to_string(),
        username,
        content,
        content_trans: None,
        timestamp,
        avatar: None,
        medal: parse_object_medal(data.get("fans_medal")),
        wealth_level: None,
        uid,
        color: 16_777_215,
        guard_level: 0,
        is_admin: false,
        dm_type: 0,
        price: None,
        gift_name: None,
        count: Some(click_time),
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
        extra: EventExtra {
            // 点赞点击事件与交互事件共用 action=1 的语义不合适，这里只补头像
            avatar_frame: None,
            ..EventExtra::default()
        },
    })
}

pub(crate) fn parse_array_medal(value: Option<&Value>) -> Option<Medal> {
    let arr = value.and_then(Value::as_array).filter(|a| !a.is_empty())?;
    let name = arr
        .get(1)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let level = arr.get(0).and_then(value_as_u64).unwrap_or_default();
    let is_light = arr.get(11).and_then(value_as_u64).unwrap_or(0) as u8;
    (!name.trim().is_empty()).then_some(Medal {
        name,
        level,
        is_light,
    })
}

pub(crate) fn parse_object_medal(value: Option<&Value>) -> Option<Medal> {
    let value = value?;
    let name = value
        .get("medal_name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let level = value
        .get("medal_level")
        .and_then(value_as_u64)
        .unwrap_or_default();
    let is_light = value
        .get("is_lighted")
        .and_then(value_as_u64)
        .or_else(|| value.get("is_light").and_then(value_as_u64))
        .unwrap_or(0) as u8;
    (!name.trim().is_empty()).then_some(Medal {
        name,
        level,
        is_light,
    })
}

pub fn make_packet(body: &[u8], operation: u32) -> Result<Vec<u8>, String> {
    let pack_len = (HEADER_SIZE + body.len()) as u32;
    let mut packet = Vec::with_capacity(pack_len as usize);
    packet.extend_from_slice(&pack_len.to_be_bytes());
    packet.extend_from_slice(&(HEADER_SIZE as u16).to_be_bytes());
    packet.extend_from_slice(&1u16.to_be_bytes());
    packet.extend_from_slice(&operation.to_be_bytes());
    packet.extend_from_slice(&1u32.to_be_bytes());
    packet.extend_from_slice(body);
    Ok(packet)
}

fn decompress_brotli(body: &[u8]) -> Result<Vec<u8>, String> {
    let mut decompressor = Decompressor::new(body, 4096);
    let mut output = Vec::new();
    decompressor
        .read_to_end(&mut output)
        .map_err(|error| error.to_string())?;
    Ok(output)
}

fn decompress_zlib(body: &[u8]) -> Result<Vec<u8>, String> {
    let mut decoder = ZlibDecoder::new(body);
    let mut output = Vec::new();
    decoder
        .read_to_end(&mut output)
        .map_err(|error| error.to_string())?;
    Ok(output)
}

pub(crate) fn value_as_u64(value: &Value) -> Option<u64> {
    value
        .as_u64()
        .or_else(|| value.as_i64().and_then(|number| u64::try_from(number).ok()))
}

/// 时间戳统一到 Unix 秒。B 站各消息的时间单位不统一：DANMU_MSG 的
/// info[0][4] 下发的是毫秒，礼物/SC/舰长/互动下发的是秒，INTERACT_WORD_V2
/// 还专设了 timestamp_ms 字段。前端一律按秒 ×1000 换算，毫秒值不除
/// 会让日期跳到几万年之后（右键菜单里显示成 58831 年）。
pub(crate) fn to_unix_seconds(raw: u64) -> u64 {
    // 真实秒级时间戳（到 2286 年）不会超过 1e10；1e11 以上按毫秒、
    // 1e14 以上按微秒、1e17 以上按纳秒处理。B 站各命令混用了这几种单位：
    // DANMU_MSG 用毫秒，INTERACT_WORD / ENTRY_EFFECT 的 trigger_time 用纳秒。
    if raw >= 100_000_000_000_000_000 {
        raw / 1_000_000_000
    } else if raw >= 100_000_000_000_000 {
        raw / 1_000_000
    } else if raw >= 100_000_000_000 {
        raw / 1000
    } else {
        raw
    }
}

/// 消息 id 归一化：数字与数字字符串都转成字符串，保证同一条消息的不同
/// 下发形态（如 SC 的 SUPER_CHAT_MESSAGE / _JPN 两种命令）得到同一个 id。
fn value_as_id_string(value: &Value) -> Option<String> {
    if let Some(text) = value.as_str() {
        let trimmed = text.trim();
        return (!trimmed.is_empty()).then(|| trimmed.to_string());
    }
    value_as_u64(value).map(|number| number.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// 真实捕获的 SEND_GIFT_V2 样本（取自 JLiverTool 测试，MIT License）
    const SAMPLE_PB: &str = "CMqAHRIGWGlucmVhGkpodHRwczovL2kxLmhkc2xiLmNvbS9iZnMvZmFjZS80NDMxMmNmNWExODQwNWE5NzUyNzQyZjRlODdmYThlNmFiODE1YzAyLmpwZyIHIzAwRDFGMSgDQicIy5WyHSgqMgbovbToiq84i8L9B0CLwv0HSISh/wdQ/9GfA1gBYANSjAUIxIkCEgnkurrmsJTnpagYASABKGQwZDhkQgRnb2xkShM0Nzk3MDQ2ODc4OTcxNjYzMzYwULuu/tIGWAFiOWJhdGNoOmdpZnQ6Y29tYm9faWQ6NDc1MjEwOjYxNjM5MzcxOjMzOTg4OjE3ODQ2NDk1MzEuODExOWgKcGR4BYUBAACAP4gBAZIBBuaKleWWgsABhoSoDuoBGAoR6L205LyKSm9pX0NoYW5uZWwQy5WyHYoC6QEIy5WyHRLhAQoR6L205LyKSm9pX0NoYW5uZWwSSmh0dHBzOi8vaTAuaGRzbGIuY29tL2Jmcy9mYWNlLzZjOGIzMTMwYWE5YmVkMGU0NjI1YWEwOWEzY2U1M2Q4NWVhMTJmM2UuanBnMl8KEei9tOS8ikpvaV9DaGFubmVsEkpodHRwczovL2kwLmhkc2xiLmNvbS9iZnMvZmFjZS82YzhiMzEzMGFhOWJlZDBlNDYyNWFhMDlhM2NlNTNkODVlYTEyZjNlLmpwZzofCAcSG2JpbGliaWxpIOebtOaSremrmOiDveS4u+aSrZICAJoC5QEKSmh0dHBzOi8vczEuaGRzbGIuY29tL2Jmcy9saXZlLzcxNjRjOTU1ZWMwZWQ3NTM3NDkxZDE4OWI4MjFjYzY4ZjFiZWEyMGQucG5nEktodHRwczovL2kwLmhkc2xiLmNvbS9iZnMvbGl2ZS81YTIwMTIwOTRiYjg3NWEwNGVhN2QwMzZlZGRlM2U5YzAwMTI3ZWMyLndlYnAqSmh0dHBzOi8vaTAuaGRzbGIuY29tL2Jmcy9saXZlL2E5ZjVkMWY5MDM1ODJjZmYxOGY5NDAxNGY1MWFmYWYwMTJmMGUyZjkuZ2lmqgIAWAFqAggpeu8CCMqAHRK3AQoGWGlucmVhEkpodHRwczovL2kxLmhkc2xiLmNvbS9iZnMvZmFjZS80NDMxMmNmNWExODQwNWE5NzUyNzQyZjRlODdmYThlNmFiODE1YzAyLmpwZzJUCgZYaW5yZWESSmh0dHBzOi8vaTEuaGRzbGIuY29tL2Jmcy9mYWNlLzQ0MzEyY2Y1YTE4NDA1YTk3NTI3NDJmNGU4N2ZhOGU2YWI4MTVjMDIuanBnOgsg////////////ARquAQoG6L206IqvECoYi8L9ByCEof8HKP/RnwMwi8L9B0gBUMuVsh1YA2Dm+yNqSmh0dHBzOi8vaTAuaGRzbGIuY29tL2Jmcy9saXZlLzQ4MzYwYzhmM2I3ZGU4MDMxZTg2ZmYxZWY0YTJkZmMwZWMyYTYxYzIucG5negkjQTc3M0YxOTmCAQkjQTc3M0YxOTmKAQcjRDQ3QUZGkgEHI0ZGRkZGRpoBCSNBNzczRjFFNg==";

    #[test]
    fn parse_send_gift_v2_sample() {
        let body = json!({
            "cmd": "SEND_GIFT_V2",
            "data": { "dmscore": 1190, "pb": SAMPLE_PB }
        });
        let events = parse_danmaku_events(&body, 12345);
        assert_eq!(events.len(), 1);
        let event = &events[0];
        assert_eq!(event.event_type, "gift");
        assert_eq!(event.room_id, 12345);
        assert_eq!(event.uid, 475210);
        assert_eq!(event.username, "Xinrea");
        assert_eq!(event.gift_name.as_deref(), Some("人气票"));
        assert_eq!(event.count, Some(1));
        assert_eq!(event.price, Some(100));
        assert_eq!(event.timestamp, 1784649531);
        assert!(event.content.contains("投喂"));
        let medal = event.medal.as_ref().expect("medal expected");
        assert_eq!(medal.name, "轴芯");
        assert_eq!(medal.level, 42);
    }

    #[test]
    fn parse_send_gift_v2_rejected_when_pb_missing() {
        let body = json!({ "cmd": "SEND_GIFT_V2", "data": { "dmscore": 1 } });
        assert!(parse_danmaku_events(&body, 1).is_empty());
    }

    #[test]
    fn danmaku_millisecond_timestamp_is_converted_to_seconds() {
        // 回归：DANMU_MSG 的 info[0][4] 是毫秒（真实抓包 1723979200649）。
        // 直接当成秒塞进事件，前端 new Date(ts*1000) 会显示成 58831 年，
        // 而礼物用秒级字段所以时间正常——右键菜单时间错误即由此而来。
        let body = json!({
            "cmd": "DANMU_MSG",
            "info": [
                [0, 1, 25, 16_777_215, 1_723_979_200_649u64, -1312973962, 0, "0bc8acd0", 0, 0, 0, "", 0, "{}", "{}", {}],
                "测试弹幕",
                [123, "测试用户", "", 0, 0, 0, 0, 0, 0],
            ],
        });
        let events = parse_danmaku_events(&body, 1);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].timestamp, 1_723_979_200);
        // 秒级时间戳必须落在合理区间，防止再次回退成毫秒
        assert!((1_600_000_000..=2_000_000_000).contains(&events[0].timestamp));
    }

    #[test]
    fn danmaku_second_timestamp_is_left_untouched() {
        // 上游若改成秒级下发，不应被二次缩放
        let body = json!({
            "cmd": "DANMU_MSG",
            "info": [
                [0, 1, 25, 16_777_215, 1_723_979_200u64, -1312973962, 0, "", 0, 0, 0, "", 0, "{}", "{}", {}],
                "弹幕",
                [1, "用户", "", 0, 0, 0, 0, 0, 0],
            ],
        });
        let events = parse_danmaku_events(&body, 1);
        assert_eq!(events[0].timestamp, 1_723_979_200);
    }

    #[test]
    fn danmaku_missing_timestamp_falls_back_to_now() {
        // 缺 info[0][4] 时不能留 0，否则右键菜单整行时间消失
        let body = json!({
            "cmd": "DANMU_MSG",
            "info": [
                [0, 1, 25, 16_777_215],
                "弹幕",
                [1, "用户", "", 0, 0, 0, 0, 0, 0],
            ],
        });
        let events = parse_danmaku_events(&body, 1);
        assert_eq!(events.len(), 1);
        let now = system_unix_now();
        assert!(events[0].timestamp > 0 && now.abs_diff(events[0].timestamp) < 60);
    }

    #[test]
    fn danmaku_bubble_color_comes_with_the_message() {
        // 回归：气泡配色随 DANMU_MSG 的 info[0][11] 一起下发（实测抓包确认），
        // 不在 dm_v2 里（dm_v2 恒空串），也不在 info[0][10]（那是样式 ID，0=无气泡）。
        // 曾误判"WS 不下发"，改用历史接口轮询回填——纯属多余，且请求量巨大。
        let body = json!({
            "cmd": "DANMU_MSG:4:0:2:2:2:0",
            "dm_v2": "",
            "info": [
                [0, 4, 25, 14_893_055u64, 1_794_396_320_815u64, -1_224_305_149, 0, "285c906d",
                 0, 0, 43, "#1453BAFF,#3353BAFF,#3353BAFF", 1, {}, "{}", {}, {}, 43],
                "比心",
                [646190245, "钻头碧翠丝", "", 0, 0, 0, 0, 0, 0],
            ],
        });
        let events = parse_danmaku_events(&body, 1820703922);
        assert_eq!(events.len(), 1);
        assert_eq!(
            events[0].bubble_color.as_deref(),
            Some("#1453BAFF,#3353BAFF,#3353BAFF")
        );
    }

    #[test]
    fn danmaku_without_bubble_has_no_color() {
        // 普通弹幕 info[0][10]=0、info[0][11]=""，不应产出气泡色
        let body = json!({
            "cmd": "DANMU_MSG",
            "info": [
                [0, 1, 25, 16_777_215u64, 1_723_979_200_649u64, -1312973962, 0, "",
                 0, 0, 0, "", 0, "{}", "{}", {}],
                "普通弹幕",
                [1, "普通用户", "", 0, 0, 0, 0, 0, 0],
            ],
        });
        let events = parse_danmaku_events(&body, 1);
        assert_eq!(events[0].bubble_color, None);
    }

    #[test]
    fn stop_live_room_list_never_marks_current_room_offline() {
        // 回归：STOP_LIVE_ROOM_LIST 是全站下播广播（列出的是其他房间），
        // 曾用 starts_with("STOP_LIVE") 裸匹配导致直播间正常时误报"下播了"。
        let body = json!({
            "cmd": "STOP_LIVE_ROOM_LIST",
            "data": { "room_id_list": [111, 222, 333] }
        });
        assert!(
            parse_danmaku_events(&body, 999).is_empty(),
            "全站下播广播不应产出当前房间的下播事件"
        );
    }

    #[test]
    fn preparing_still_marks_room_offline() {
        // 真正的下播命令 PREPARING 仍应产出 preparing 系统行
        let body = json!({ "cmd": "PREPARING", "roomid": 999, "send_time": 1_700_000_000_000u64 });
        let events = parse_danmaku_events(&body, 999);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event_type, "preparing");
    }

    #[test]
    fn live_event_id_is_stable_across_nodes() {
        // 回归：id 曾拼接本机纳秒，导致两个节点录到同一场开播时得到不同 id。
        let body = json!({ "cmd": "LIVE", "roomid": 999, "live_time": 1_700_000_000u64 });
        let first = parse_danmaku_events(&body, 999);
        let second = parse_danmaku_events(&body, 999);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].id, "live-999-1700000000");
        assert_eq!(first[0].id, second[0].id);
    }

    #[test]
    fn danmaku_id_prefers_id_str_over_info_0_5() {
        // 回归：`info[0][5]` 不是 dmid（协议文档标为 unknown）。实测 30 秒内
        // 8 条不同用户、不同内容的弹幕共用了同一个 basic[5] 值，云端去重会
        // 把它们当成同一条。真实唯一 id 在 `extra.id_str`。
        let with_id_str = json!({
            "cmd": "DANMU_MSG",
            "info": [
                [0, 1, 25, 16777215, 1_800_000_061_234i64, 1_797_085_107i64, 0, "",
                 0, 0, 0, "", 0, {}, {},
                 {"extra": "{\"id_str\":\"4524065ceff94df402e205ccdc6b1d571760\"}"}],
                "？",
                [12_300_143, "观众"]
            ]
        });
        let events = parse_danmaku_events(&with_id_str, 999);
        assert_eq!(events.len(), 1);
        assert_eq!(
            events[0].id, "4524065ceff94df402e205ccdc6b1d571760",
            "有 id_str 时必须用它"
        );

        // 没有 id_str 时回退到 basic[5]（旧行为），保证老数据仍能解析。
        let without_id_str = json!({
            "cmd": "DANMU_MSG",
            "info": [
                [0, 1, 25, 16777215, 1_800_000_061_234i64, 1_797_085_107i64, 0, "",
                 0, 0, 0, "", 0, {}, {}],
                "？",
                [12_300_143, "观众"]
            ]
        });
        let events = parse_danmaku_events(&without_id_str, 999);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, "1797085107");
    }

    #[test]
    fn interact_word_v2_without_uid_uses_millisecond_timestamp() {
        // 真实匿名 payload：无字段 1（uid），字段 7 秒、字段 8 毫秒。
        // 此前 id 用 uid（恒 0）+ 秒，同秒多条进场会撞车。
        use base64::Engine;
        fn varint(mut value: u64, out: &mut Vec<u8>) {
            loop {
                let byte = (value & 0x7f) as u8;
                value >>= 7;
                if value == 0 {
                    out.push(byte);
                    break;
                }
                out.push(byte | 0x80);
            }
        }
        fn field_varint(field: u64, value: u64, out: &mut Vec<u8>) {
            varint((field << 3) | 0, out);
            varint(value, out);
        }
        fn field_bytes(field: u64, value: &[u8], out: &mut Vec<u8>) {
            varint((field << 3) | 2, out);
            varint(value.len() as u64, out);
            out.extend_from_slice(value);
        }

        let mut pb = Vec::new();
        field_bytes(2, "0***".as_bytes(), &mut pb); // uname（打码）
        field_varint(5, 1, &mut pb); // msg_type = 进场
        field_varint(6, 527_206, &mut pb); // room_id
        field_varint(7, 1_797_061_886, &mut pb); // 秒
        field_varint(8, 1_797_061_886_946, &mut pb); // 毫秒

        let body = json!({
            "cmd": "INTERACT_WORD_V2",
            "data": { "pb": base64::engine::general_purpose::STANDARD.encode(&pb) }
        });
        let events = parse_danmaku_events(&body, 527_206);
        assert_eq!(events.len(), 1, "应解析出一条进场事件");
        let event = &events[0];
        assert_eq!(event.event_type, "entry");
        assert_eq!(event.uid, 0, "匿名 payload 没有 uid");
        assert_eq!(event.timestamp, 1_797_061_886);
        assert_eq!(
            event.id, "interact-527206-1797061886946",
            "无 uid 时用毫秒时间戳保证同秒内唯一"
        );
    }

    #[test]
    fn interact_word_v2_without_timestamp_is_dropped() {
        // payload 连时间都没有时不能产出事件：归档里时间未知的记录无法排序。
        use base64::Engine;
        fn varint(mut value: u64, out: &mut Vec<u8>) {
            loop {
                let byte = (value & 0x7f) as u8;
                value >>= 7;
                if value == 0 {
                    out.push(byte);
                    break;
                }
                out.push(byte | 0x80);
            }
        }
        let mut pb = Vec::new();
        varint((2 << 3) | 2, &mut pb);
        varint(4, &mut pb);
        pb.extend_from_slice("0***".as_bytes());
        varint((5 << 3) | 0, &mut pb);
        varint(1, &mut pb);

        let body = json!({
            "cmd": "INTERACT_WORD_V2",
            "data": { "pb": base64::engine::general_purpose::STANDARD.encode(&pb) }
        });
        assert!(parse_danmaku_events(&body, 527_206).is_empty());
    }

    #[test]
    fn like_click_without_timestamp_is_dropped() {
        // 回归：点赞事件的时间曾回退成 0 并上传，云端校验拒绝整个批次（422）。
        let body = json!({
            "cmd": "LIKE_INFO_V3_CLICK",
            "data": { "uid": 1, "uname": "观众", "click_time": 1 }
        });
        assert!(parse_danmaku_events(&body, 527_206).is_empty());

        // 根级 send_time 存在时（登录连接下发）仍应产出事件
        let with_send_time = json!({
            "cmd": "LIKE_INFO_V3_CLICK",
            "send_time": 1_797_061_886_946u64,
            "data": { "uid": 1, "uname": "观众", "click_time": 1 }
        });
        let events = parse_danmaku_events(&with_send_time, 527_206);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].timestamp, 1_797_061_886);
    }

    #[test]
    fn parse_super_chat_jpn_variant() {
        // 回归：JPN 是 SC 的日语/双语变体，此前精确匹配漏掉导致该类房间 SC 不显示。
        // 样本取自 bilibili-API-collect message_stream.md 的 SUPER_CHAT_MESSAGE_JPN 示例
        let body = json!({
            "cmd": "SUPER_CHAT_MESSAGE_JPN",
            "data": {
                "id": "3790747",
                "uid": "394060741",
                "price": 30,
                "message": "棉花！！转盘中了武器后，上号30抽3武器，救命！！！",
                "background_color": "#EDF5FF",
                "background_price_color": "#7497CD",
                "background_bottom_color": "#2A60B2",
                "start_time": 1_650_363_318u64,
                "medal_info": {
                    "target_id": 1_871_001,
                    "anchor_roomid": 103,
                    "medal_level": 24,
                    "medal_name": "棉花花",
                    "medal_color": "#1a544b"
                },
                "user_info": {
                    "uname": "改了名真的能中吗",
                    "face": "http://i1.hdslb.com/bfs/face/e2391f132cd981fb70468a8ce9418513e959eb10.jpg",
                    "guard_level": 3
                },
                "gift": { "num": 1, "gift_id": 12000, "gift_name": "醒目留言" }
            },
            "roomid": "34348"
        });
        let events = parse_danmaku_events(&body, 34348);
        assert_eq!(events.len(), 1);
        let event = &events[0];
        assert_eq!(event.event_type, "superChat");
        assert_eq!(event.room_id, 34348);
        assert_eq!(event.username, "改了名真的能中吗");
        assert_eq!(event.price, Some(30));
        assert_eq!(event.timestamp, 1_650_363_318);
        assert!(event.content.contains("棉花"));
        let medal = event.medal.as_ref().expect("medal expected");
        assert_eq!(medal.name, "棉花花");
        assert_eq!(medal.level, 24);
    }

    #[test]
    fn super_chat_regular_and_jpn_share_the_same_id() {
        // 回归：同一笔 SC 会以 SUPER_CHAT_MESSAGE 与 SUPER_CHAT_MESSAGE_JPN
        // 各下发一次，data.id 一个可能是数字、一个是字符串。id 不归一化会
        // 让去重失效，弹幕窗里同一笔 SC 显示两遍。
        let base = json!({
            "uid": "394060741",
            "price": 30,
            "message": "正文",
            "start_time": 1_650_363_318u64,
            "user_info": { "uname": "用户" },
        });
        let mut regular = base.clone();
        regular["id"] = json!(6522809u64);
        let mut jpn = base;
        jpn["id"] = json!("6522809");
        jpn["message_jpn"] = json!("翻訳");

        let regular_event = parse_super_chat(
            &json!({ "cmd": "SUPER_CHAT_MESSAGE", "data": regular }),
            34348,
        )
        .expect("regular SC should parse");
        let jpn_event = parse_super_chat(
            &json!({ "cmd": "SUPER_CHAT_MESSAGE_JPN", "data": jpn }),
            34348,
        )
        .expect("jpn SC should parse");

        assert_eq!(regular_event.id, "6522809");
        assert_eq!(jpn_event.id, regular_event.id);
        assert_eq!(regular_event.content_trans, None);
        // JPN 载荷未带 trans_mark 时 message_jpn 只是平台自动机翻，不算开启翻译
        assert_eq!(jpn_event.content_trans, None);
    }

    #[test]
    fn super_chat_ignores_auto_japanese_translation_when_not_enabled() {
        // 回归：部分直播间（如虚拟主播区）会对每笔 SC 下发 SUPER_CHAT_MESSAGE_JPN
        // 的 message_jpn 日语机翻，即使发送者没有开启同步翻译。真实样本同 id=5806193：
        // 普通消息 trans_mark=0、message_trans=""，JPN 消息不带 trans_mark 但 message_jpn 非空。
        let regular = json!({
            "cmd": "SUPER_CHAT_MESSAGE",
            "data": {
                "id": 5806193u64, "uid": "1", "price": 100,
                "message": "阿呆啊不鲸宝生日快乐!",
                "message_trans": "", "trans_mark": 0,
                "user_info": { "uname": "用户" },
            }
        });
        let jpn = json!({
            "cmd": "SUPER_CHAT_MESSAGE_JPN",
            "data": {
                "id": "5806193", "uid": "1", "price": 100,
                "message": "阿呆啊不鲸宝生日快乐!",
                "message_jpn": "お誕生日おめでとう！",
                "user_info": { "uname": "用户" },
            }
        });
        assert_eq!(parse_danmaku_events(&regular, 1)[0].content_trans, None);
        assert_eq!(parse_danmaku_events(&jpn, 1)[0].content_trans, None);
    }

    #[test]
    fn super_chat_blank_translation_is_treated_as_absent() {
        // 真实 JPN 样本里 message_jpn 常是空字符串：不能因此渲染出空译文行
        let body = json!({
            "cmd": "SUPER_CHAT_MESSAGE_JPN",
            "data": {
                "id": "1",
                "uid": "2",
                "price": 30,
                "message": "原文",
                "message_jpn": "",
                "user_info": { "uname": "用户" },
            }
        });
        let events = parse_danmaku_events(&body, 1);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].content_trans, None);
    }

    #[test]
    fn super_chat_only_shows_translation_when_sender_enabled_it() {
        // 回归：B 站对每笔 SC 都下发 message_trans 字段，但没勾选翻译时是空串且
        // trans_mark=0。只有勾了「同步翻译」（trans_mark=1）才展示译文。
        let plain = json!({
            "cmd": "SUPER_CHAT_MESSAGE",
            "data": {
                "id": "1", "uid": "2", "price": 30,
                "message": "没勾翻译",
                "message_trans": "", "trans_mark": 0,
                "user_info": { "uname": "用户" },
            }
        });
        let events = parse_danmaku_events(&plain, 1);
        assert_eq!(events[0].content_trans, None, "空串译文不能显示");

        // trans_mark=0 时即使字段意外非空也不展示
        let marked_untranslated = json!({
            "cmd": "SUPER_CHAT_MESSAGE",
            "data": {
                "id": "2", "uid": "2", "price": 30,
                "message": "没勾翻译",
                "message_trans": "不应展示", "trans_mark": 0,
                "user_info": { "uname": "用户" },
            }
        });
        let events = parse_danmaku_events(&marked_untranslated, 1);
        assert_eq!(events[0].content_trans, None, "trans_mark=0 不能显示译文");

        let translated = json!({
            "cmd": "SUPER_CHAT_MESSAGE",
            "data": {
                "id": "3", "uid": "2", "price": 30,
                "message": "勾了翻译",
                "message_trans": "私は黙ってコストをかけた", "trans_mark": 1,
                "user_info": { "uname": "用户" },
            }
        });
        let events = parse_danmaku_events(&translated, 1);
        assert_eq!(
            events[0].content_trans.as_deref(),
            Some("私は黙ってコストをかけた")
        );

        // JPN 载荷显式带 trans_mark=1 时 message_jpn 仍可作译文
        let translated_jpn = json!({
            "cmd": "SUPER_CHAT_MESSAGE_JPN",
            "data": {
                "id": "4", "uid": "2", "price": 30,
                "message": "勾了翻译",
                "message_jpn": "私は黙ってコストをかけた", "trans_mark": 1,
                "user_info": { "uname": "用户" },
            }
        });
        let events = parse_danmaku_events(&translated_jpn, 1);
        assert_eq!(
            events[0].content_trans.as_deref(),
            Some("私は黙ってコストをかけた")
        );
    }

    #[test]
    fn super_chat_falls_back_to_trans_when_jpn_is_blank() {
        // 边界：message_jpn 存在但为空白时，仍应回退去取 message_trans。
        // 旧实现用 or_else，Some("") 会挡住后面的回退分支，导致译文丢失。
        let body = json!({
            "cmd": "SUPER_CHAT_MESSAGE_JPN",
            "data": {
                "id": "3", "uid": "2", "price": 30,
                "message": "原文",
                "message_jpn": "   ",
                "message_trans": "機翻のテキスト", "trans_mark": 1,
                "user_info": { "uname": "用户" },
            }
        });
        let events = parse_danmaku_events(&body, 1);
        assert_eq!(events[0].content_trans.as_deref(), Some("機翻のテキスト"));
    }
}
