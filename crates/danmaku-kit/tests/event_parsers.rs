//! 新增事件解析器的行为测试。
//!
//! 覆盖从 LAPLACE Chat SDK 移植过来的命令：每条至少验证事件类型、
//! 关键字段与时间单位，防止字段名写错却因"编译通过"而漏检。

use danmaku_kit::protocol::parse_danmaku_events;
use serde_json::json;

fn first_event(command: serde_json::Value, room: u64) -> danmaku_kit::DanmakuEvent {
    let events = parse_danmaku_events(&command, room);
    assert_eq!(events.len(), 1, "期望 1 条事件，实际 {events:?}");
    events.into_iter().next().unwrap()
}

#[test]
fn online_update_reports_viewer_and_rank_counts() {
    let event = first_event(
        json!({ "cmd": "ONLINE_RANK_COUNT", "data": { "count": 12, "online_count": 3456 } }),
        7,
    );
    assert_eq!(event.event_type, "online");
    assert_eq!(event.count, Some(12));
    assert_eq!(event.extra.online, Some(3456));
    assert_eq!(event.content, "12 高能榜");
}

#[test]
fn likes_update_and_watched_change_keep_totals() {
    let likes = first_event(
        json!({ "cmd": "LIKE_INFO_V3_UPDATE", "data": { "click_count": 98_765 } }),
        7,
    );
    assert_eq!(likes.event_type, "likes");
    assert_eq!(likes.extra.likes, Some(98_765));

    let watched = first_event(
        json!({ "cmd": "WATCHED_CHANGE", "data": { "num": 4321 } }),
        7,
    );
    assert_eq!(watched.event_type, "watched");
    assert_eq!(watched.extra.watched, Some(4321));
    assert_eq!(watched.content, "观看人数 4321");
}

#[test]
fn room_meta_reports_fans_and_fans_club() {
    let event = first_event(
        json!({ "cmd": "ROOM_REAL_TIME_MESSAGE_UPDATE", "data": { "fans": 100, "fans_club": 20 } }),
        7,
    );
    assert_eq!(event.event_type, "roomMeta");
    assert_eq!(event.extra.fans, Some(100));
    assert_eq!(event.extra.fansclub, Some(20));
}

#[test]
fn room_change_keeps_title_and_area() {
    let event = first_event(
        json!({
            "cmd": "ROOM_CHANGE",
            "data": { "title": "新标题", "area_name": "虚拟主播", "parent_area_name": "虚拟" }
        }),
        7,
    );
    assert_eq!(event.event_type, "roomName");
    assert_eq!(event.content, "新标题");
    assert_eq!(event.extra.area.as_deref(), Some("虚拟主播"));
    assert_eq!(event.extra.parent_area.as_deref(), Some("虚拟"));
}

#[test]
fn room_mute_on_and_off_carry_length() {
    let on = first_event(
        json!({ "cmd": "ROOM_SILENT_ON", "data": { "msg": "全站静默", "type": "level", "level": 1, "second": 300 } }),
        7,
    );
    assert_eq!(on.event_type, "roomMuteOn");
    assert_eq!(on.extra.mute_length, Some(300));
    assert_eq!(on.extra.mute_level, Some(1));

    let off = first_event(
        json!({ "cmd": "ROOM_SILENT_OFF", "data": { "msg": "静默解除", "type": "level", "level": 1, "second": 0 } }),
        7,
    );
    assert_eq!(off.event_type, "roomMuteOff");
}

#[test]
fn user_block_keeps_operator_and_expiry_in_millis() {
    let event = first_event(
        json!({
            "cmd": "ROOM_BLOCK_MSG",
            "data": { "uid": 42, "uname": "捣乱的人", "operator": 2, "block_expired": 60, "vaild_period": "1 分钟" }
        }),
        7,
    );
    assert_eq!(event.event_type, "userBlock");
    assert_eq!(event.uid, 42);
    assert_eq!(event.extra.operator, Some(2));
    // 禁言到期时间与事件内其他时间字段一样，保持 Unix 秒
    assert_eq!(event.extra.block_expired, Some(60));
    assert_eq!(event.extra.valid_period.as_deref(), Some("1 分钟"));
}

#[test]
fn warning_and_cutoff_share_the_same_shape() {
    let warning = first_event(json!({ "cmd": "WARNING", "msg": "请勿违规" }), 7);
    assert_eq!(warning.event_type, "liveWarning");
    assert_eq!(warning.content, "请勿违规");

    let cutoff = first_event(json!({ "cmd": "CUT_OFF", "msg": "直播已切断" }), 7);
    assert_eq!(cutoff.event_type, "liveCutoff");
    assert_eq!(cutoff.content, "直播已切断");
}

#[test]
fn notice_joins_only_text_segments() {
    let event = first_event(
        json!({
            "cmd": "COMMON_NOTICE_DANMAKU",
            "data": {
                "content_segments": [
                    { "type": 1, "text": "xxx 送出 ", "font_color": "#FB7299" },
                    { "type": 2, "text": "不该出现" },
                    { "type": 1, "text": "很多礼物" }
                ],
                "terminals": [1, 3]
            }
        }),
        7,
    );
    assert_eq!(event.event_type, "notice");
    assert_eq!(event.content, "xxx 送出 很多礼物");
    assert_eq!(event.extra.terminals, vec![1, 3]);
}

#[test]
fn entry_effect_reports_guard_and_background() {
    let event = first_event(
        json!({
            "cmd": "ENTRY_EFFECT",
            "data": {
                "id": 9,
                "uid": 555,
                "uinfo": { "base": { "name": "舰长" }, "medal": { "name": "粉丝牌", "level": 21, "is_light": 1 } },
                "face": "http://i0.hdslb.com/a.png",
                "privilege_type": 3,
                "copy_writing_v2": "<%舰长%> 来了",
                "copy_color": "#F7F7F7",
                "highlight_color": "#FF0000",
                "effective_time": 6,
                "basemap_url": "https://x/bg.png",
                "show_avatar": 1,
                "wealthy_info": { "level": 30 },
                "trigger_time": 1_680_586_909_839_989_500u64
            }
        }),
        7,
    );
    assert_eq!(event.event_type, "entryEffect");
    assert_eq!(event.uid, 555);
    assert_eq!(event.username, "舰长");
    assert_eq!(event.guard_level, 3);
    assert_eq!(event.content, "<%舰长%> 来了");
    assert_eq!(event.extra.duration, Some(6));
    assert_eq!(event.extra.effect_id, Some(9));
    assert_eq!(event.extra.show_wealth_medal, Some(true));
    // 头像统一提升到 https
    assert_eq!(event.avatar.as_deref(), Some("https://i0.hdslb.com/a.png"));
    // 微秒级 trigger_time 归一成秒
    assert_eq!(event.timestamp, 1_680_586_909);
    assert_eq!(event.medal.as_ref().map(|medal| medal.level), Some(21));
}

#[test]
fn effect_danmaku_keeps_raw_segments() {
    let event = first_event(
        json!({
            "cmd": "EFFECT_DANMAKU_MSG",
            "send_time": 1_723_979_200_649u64,
            "data": {
                "sender_uinfo": { "uid": 88, "base": { "name": "送礼人", "face": "http://x/a.png" } },
                "goods_info": { "action": "投喂", "name": "火箭", "num": "x7", "prefix": "给主播", "text": "加油" }
            }
        }),
        7,
    );
    assert_eq!(event.event_type, "effectMessage");
    assert_eq!(event.content, "投喂 火箭 x7 给主播 加油");
    // 上游会把 num 里的 x 换成全角 ×
    assert_eq!(
        event.extra.message_raw.as_ref().unwrap()["num"],
        json!("×7")
    );
    assert_eq!(event.timestamp, 1_723_979_200);
}

#[test]
fn mvp_converts_price_to_yuan_and_duration() {
    let event = first_event(
        json!({
            "cmd": "USER_VIRTUAL_MVP",
            "data": {
                "action": "解锁",
                "effect_id": 3,
                "goods_icon": "http://x/icon.png",
                "goods_name": "守护圣法师x7天",
                "goods_num": 7,
                "goods_price": 30_000,
                "timestamp": 1_723_979_200,
                "uid": 9,
                "uname": "MVP",
                "user_guard_level": 1
            }
        }),
        7,
    );
    assert_eq!(event.event_type, "mvp");
    assert_eq!(event.price, Some(30_000));
    assert_eq!(event.extra.price_normalized, Some(30.0));
    assert_eq!(event.extra.mvp_amount, Some(7));
    assert_eq!(event.extra.action_text.as_deref(), Some("解锁"));
    // 30 元落在 30–50 档，特效 60 秒
    assert_eq!(event.extra.duration, Some(60));
}

#[test]
fn mod_commands_report_targets_and_lists() {
    let assign = first_event(
        json!({ "cmd": "room_admin_entrance", "uid": 66, "msg": "任命房管" }),
        7,
    );
    assert_eq!(assign.event_type, "modAssign");
    assert_eq!(assign.extra.r#mod, Some(66));

    let revoke = first_event(
        json!({ "cmd": "ROOM_ADMIN_REVOKE", "data": { "uid": 67, "msg": "撤销房管" } }),
        7,
    );
    assert_eq!(revoke.event_type, "modRevoke");
    assert_eq!(revoke.extra.r#mod, Some(67));

    let list = first_event(
        json!({ "cmd": "ROOM_ADMINS", "data": { "uids": [1, 2, 3] } }),
        7,
    );
    assert_eq!(list.event_type, "modList");
    assert_eq!(list.extra.mods, vec![1, 2, 3]);
}

#[test]
fn recall_and_sc_delete_target_original_ids() {
    let recall = first_event(
        json!({ "cmd": "RECALL_DANMU_MSG", "data": { "recall_type": 2, "target_id": 12_345 } }),
        7,
    );
    assert_eq!(recall.event_type, "recall");
    assert_eq!(recall.extra.recall_type, Some(2));
    assert_eq!(recall.extra.target_id.as_deref(), Some("12345"));

    let delete = first_event(
        json!({ "cmd": "SUPER_CHAT_MESSAGE_DELETE", "data": { "ids": [100, 200] } }),
        7,
    );
    assert_eq!(delete.event_type, "superChatDelete");
    assert_eq!(delete.extra.sc_ids, vec![100, 200]);

    // 空列表不应产生事件
    assert!(parse_danmaku_events(
        &json!({ "cmd": "SUPER_CHAT_MESSAGE_DELETE", "data": { "ids": [] } }),
        7
    )
    .is_empty());
}

#[test]
fn lottery_start_and_result_keep_rewards() {
    let start = first_event(
        json!({
            "cmd": "ANCHOR_LOT_START",
            "data": {
                "id": 77,
                "current_time": 1_723_979_200,
                "max_time": 300,
                "award_name": "天选时刻",
                "danmu": "参与抽奖",
                "require_text": "关注主播",
                "award_num": 1,
                "award_image": "https://x/reward.png",
                "gift_name": "小心心",
                "gift_num": 10,
                "gift_id": 5,
                "gift_price": 100
            }
        }),
        7,
    );
    assert_eq!(start.event_type, "lotteryStart");
    assert_eq!(start.extra.message_to_join.as_deref(), Some("参与抽奖"));
    assert_eq!(start.extra.reward_num, Some(1));
    assert_eq!(start.extra.gift_price, Some(100));
    assert_eq!(start.extra.price_normalized, Some(0.1));

    let result = first_event(
        json!({
            "cmd": "ANCHOR_LOT_AWARD",
            "data": {
                "id": 77,
                "award_name": "天选时刻",
                "award_num": 1,
                "award_users": [{ "uid": 888, "uname": "中奖者" }]
            }
        }),
        7,
    );
    assert_eq!(result.event_type, "lotteryResult");
    assert_eq!(result.extra.list.as_ref().unwrap()[0]["uid"], json!(888));
}

#[test]
fn red_envelope_splits_price_between_user_and_streamer() {
    let start = first_event(
        json!({
            "cmd": "POPULARITY_RED_POCKET_V2_START",
            "data": {
                "lot_id": 5,
                "sender_uid": 11,
                "sender_name": "发红包的人",
                "sender_face": "http://x/face.png",
                "current_time": 1_723_979_200,
                "danmu": "红包来了",
                "last_time": 60,
                "total_price": 2000,
                "awards": [{ "gift_id": 1, "gift_name": "礼物" }],
                "icon_url": "https://x/icon.png"
            }
        }),
        7,
    );
    assert_eq!(start.event_type, "redEnvelopeStart");
    assert_eq!(start.uid, 11);
    // 礼物红包：用户拿 80%，主播拿 20%
    assert_eq!(start.extra.price_for_users, Some(2.0));
    assert_eq!(start.extra.price_for_streamer, Some(0.5));
    assert_eq!(start.extra.duration, Some(60));

    let result = first_event(
        json!({
            "cmd": "POPULARITY_RED_POCKET_V2_WINNER_LIST",
            "data": { "lot_id": 5, "winner_info": [[1, "中奖"]] }
        }),
        7,
    );
    assert_eq!(result.event_type, "redEnvelopeResult");
}

#[test]
fn online_rank_v2_resolves_anonymous_uid() {
    let event = first_event(
        json!({
            "cmd": "ONLINE_RANK_V2",
            "data": {
                "rank_type": "online_rank",
                "online_list": [
                    { "uid": 1, "uname": "真实用户" },
                    { "uid": 0, "uinfo": { "anon": { "anon_uid": "RA_x" } } }
                ]
            }
        }),
        7,
    );
    assert_eq!(event.event_type, "onlineRank");
    let list = event.extra.list.as_ref().unwrap();
    assert_eq!(list[0]["uid"], json!(1));
    // 匿名用户得到稳定负数 uid
    assert!(list[1]["uid"].as_i64().unwrap() < 0);
    assert_eq!(event.extra.rank_type.as_deref(), Some("online_rank"));
}

#[test]
fn open_platform_events_map_to_local_types() {
    let dm = first_event(
        json!({
            "cmd": "LIVE_OPEN_PLATFORM_DM",
            "data": {
                "open_id": "123456789012345678",
                "uid": 0,
                "uname": "开放平台用户",
                "msg": "开放平台弹幕",
                "msg_id": "m1",
                "timestamp": 1_723_979_200,
                "uface": "http://x/a.png",
                "guard_level": 3,
                "fans_medal_level": 10,
                "fans_medal_name": "牌子",
                "fans_medal_wearing_status": true,
                "is_admin": false
            }
        }),
        7,
    );
    assert_eq!(dm.event_type, "danmaku");
    assert_eq!(dm.content, "开放平台弹幕");
    assert_eq!(dm.id, "m1-7-123456789012345");
    assert_eq!(dm.extra.user_type, Some(0));
    assert_eq!(dm.extra.send_type, Some(0));
    assert_eq!(dm.medal.as_ref().map(|m| m.is_light), Some(1));

    let gift = first_event(
        json!({
            "cmd": "LIVE_OPEN_PLATFORM_SEND_GIFT",
            "data": {
                "open_id": "1",
                "uid": 0,
                "uname": "送礼人",
                "gift_name": "辣条",
                "gift_num": 2,
                "gift_id": 1,
                "price": 100,
                "paid": true,
                "guard_level": 0,
                "fans_medal_level": 0,
                "fans_medal_name": "",
                "fans_medal_wearing_status": false,
                "timestamp": 1_723_979_200,
                "combo_info": { "combo_id": "batch:gift:combo_id:1:2:3:4.5", "combo_count": 1, "combo_base_num": 1 },
                "anchor_info": { "uid": 9, "uname": "主播" }
            }
        }),
        7,
    );
    assert_eq!(gift.event_type, "gift");
    assert_eq!(gift.count, Some(2));
    assert_eq!(gift.price, Some(200));
    assert_eq!(gift.extra.coin_type.as_deref(), Some("gold"));
    // combo_id 取最后一段，避免整串拼进 id
    assert!(
        gift.id.starts_with("1723979200:7:4.5:"),
        "实际 id: {}",
        gift.id
    );

    let enter = first_event(
        json!({
            "cmd": "LIVE_OPEN_PLATFORM_LIVE_ROOM_ENTER",
            "data": { "open_id": "1", "uid": 0, "uname": "观众", "timestamp": 1_723_979_200 }
        }),
        7,
    );
    assert_eq!(enter.event_type, "entry");
    assert_eq!(enter.extra.action, Some(1));
}

#[test]
fn open_platform_guard_uses_guard_table_price() {
    let event = first_event(
        json!({
            "cmd": "LIVE_OPEN_PLATFORM_GUARD",
            "data": {
                "guard_level": 3,
                "guard_num": 1,
                "timestamp": 1_723_979_200,
                "user_info": { "open_id": "1", "uid": 0, "uname": "舰长本人", "uface": "http://x/f.png" }
            }
        }),
        7,
    );
    assert_eq!(event.event_type, "guard");
    assert_eq!(event.guard_level, 3);
    // 表价 138000 金瓜子 = ¥138
    assert_eq!(event.price, Some(138_000));
    assert_eq!(event.extra.price_normalized, Some(138.0));
    assert_eq!(event.extra.toast_name.as_deref(), Some("舰长"));
}

#[test]
fn system_msg_falls_back_to_connection_notice() {
    let event = first_event(
        json!({ "cmd": "SYSTEM_MSG", "timestamp": 1_723_979_200 }),
        7,
    );
    assert_eq!(event.event_type, "system");
    assert_eq!(event.username, "系统消息");
    assert_eq!(event.content, "直播间已连接：7");
}
