//! 第一档迁移模块的公开能力测试。
//!
//! 覆盖从 DeskRadio 抽取的通用能力：Cookie 凭据、WBI 签名、buvid、
//! 事件模型序列化、直播间上下文缓冲、表情判定、FLV 解封装。

use danmaku_kit::bili::credential::BiliCredential;
use danmaku_kit::bili::wbi::{
    extract_wbi_key_from_url, get_mixin_key, sign_wbi, WbiKeyCache, WbiKeys,
};
use danmaku_kit::bili::{py_quote_plus, sign_params_sorted, unix_secs};
use danmaku_kit::emoticon::{aggregate, emoticon_meta, is_emoji_only, is_pure_emoticon};
use danmaku_kit::flv_demux::FlvDemuxer;
use danmaku_kit::live_context::LiveContext;
use danmaku_kit::models::account::LoginStatus;
use danmaku_kit::models::room::Room;
use std::collections::BTreeMap;

#[test]
fn credential_parses_cookie_and_exposes_csrf() {
    let credential = BiliCredential::from_cookie_str(
        "SESSDATA=abc,1; bili_jct=csrf-token; DedeUserID=42; buvid3=bv3; buvid4=bv4",
    );

    assert_eq!(credential.csrf(), Some("csrf-token"));
    assert!(credential.has_sessdata());
    assert!(credential.validate_for_send().is_ok());
    // SESSDATA 中没有 % 时会被百分号编码
    assert_eq!(credential.sessdata.as_deref(), Some("abc%2C1"));

    let header = credential.cookie_header();
    assert!(header.contains("SESSDATA=abc%2C1"));
    assert!(header.contains("DedeUserID=42"));
}

#[test]
fn credential_rejects_send_without_required_cookies() {
    let credential = BiliCredential::default();
    assert!(credential.validate_for_send().is_err());

    let only_csrf = BiliCredential {
        bili_jct: Some("x".into()),
        ..Default::default()
    };
    assert!(only_csrf.validate_for_send().is_err());
}

#[test]
fn anonymous_credential_generates_buvid() {
    let credential = BiliCredential::anonymous();
    assert!(credential.buvid3.as_deref().is_some_and(|v| !v.is_empty()));
    assert!(credential.buvid4.as_deref().is_some_and(|v| !v.is_empty()));
    // 匿名凭据不应带登录态
    assert!(!credential.has_sessdata());
}

#[test]
fn wbi_extracts_key_and_signs_params() {
    assert_eq!(
        extract_wbi_key_from_url(
            "https://i0.hdslb.com/bfs/wbi/7cd084941338484aae1ad9425b84077c.png"
        )
        .as_deref(),
        Some("7cd084941338484aae1ad9425b84077c")
    );

    let keys = WbiKeys {
        img_key: "7cd084941338484aae1ad9425b84077c".into(),
        sub_key: "4932caff0ff746eab6f01bf08b70ac45".into(),
    };
    let mixin = keys.mixin_key();
    assert_eq!(mixin.len(), 32);

    let mut params = BTreeMap::new();
    params.insert("foo".to_string(), "bar".to_string());
    let signed = sign_wbi(params, &mixin);
    assert!(signed.contains_key("wts"));
    assert!(signed.contains_key("w_rid"));
    assert_eq!(signed.get("foo").map(String::as_str), Some("bar"));
}

#[test]
fn wbi_cache_respects_ttl_and_store() {
    let mut cache = WbiKeyCache::default();
    assert!(cache.get_if_fresh().is_none());

    cache.store(WbiKeys {
        img_key: "a".into(),
        sub_key: "b".into(),
    });
    assert!(cache.get_if_fresh().is_some());
}

#[test]
fn mixin_key_is_deterministic_for_same_input() {
    let raw = "7cd084941338484aae1ad9425b84077c4932caff0ff746eab6f01bf08b70ac45";
    assert_eq!(get_mixin_key(raw), get_mixin_key(raw));
    assert_eq!(get_mixin_key(raw).len(), 32);
}

#[test]
fn signing_helpers_are_consistent() {
    // 两次调用应产生相同签名（参数顺序无关）
    let a = sign_params_sorted(&[("b", "2"), ("a", "1")], "secret");
    let b = sign_params_sorted(&[("a", "1"), ("b", "2")], "secret");
    assert_eq!(a, b);

    assert_eq!(py_quote_plus("a b~*"), "a+b~%2A");
    assert!(unix_secs() > 1_600_000_000);
}

#[test]
fn live_context_buffers_and_caps_events() {
    let mut context = LiveContext::new();
    for index in 0..10 {
        let event: danmaku_kit::DanmakuEvent = serde_json::from_value(serde_json::json!({
            "id": index.to_string(),
            "roomId": 1,
            "type": "danmaku",
            "username": "u",
            "content": "c",
            "timestamp": index,
            "uid": 1,
            "color": 0,
            "guardLevel": 0,
            "isAdmin": false,
            "dmType": 0
        }))
        .unwrap();
        context.push(&event);
    }

    let recent = context.recent_danmaku(3);
    assert_eq!(recent.len(), 3);
    // 只保留最近的
    assert_eq!(recent[2].timestamp, 9);
}

#[test]
fn live_context_dedupes_identical_transcripts() {
    let mut context = LiveContext::new();
    context.push_transcript("你好", 1000, 0);
    context.push_transcript(" 你好 ", 1200, 0);
    context.push_transcript("再见", 1400, 0);

    let entries = context.recent_transcripts(usize::MAX);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[1].text, "再见");
}

#[test]
fn emoticon_detects_emoji_only_content() {
    assert!(is_emoji_only("😀😀"));
    assert!(!is_emoji_only("你好😀"));
    // 空串不算纯 emoji：必须至少出现一个 emoji
    assert!(!is_emoji_only(""));
    assert!(!is_emoji_only("   "));
}

#[test]
fn emoticon_reads_metadata_from_event() {
    let event: danmaku_kit::DanmakuEvent = serde_json::from_value(serde_json::json!({
        "id": "1",
        "roomId": 1,
        "type": "danmaku",
        "username": "u",
        "content": "[表情]",
        "timestamp": 0,
        "uid": 1,
        "color": 0,
        "guardLevel": 0,
        "isAdmin": false,
        "dmType": 0,
        "emots": { "[表情]": { "url": "https://x/e.png", "width": 20, "height": 20 } }
    }))
    .unwrap();

    let meta = emoticon_meta(&event).expect("表情元信息缺失");
    assert_eq!(meta.url.as_deref(), Some("https://x/e.png"));
    // 带表情的文字弹幕（dm_type=0）不算纯表情
    assert!(!is_pure_emoticon(&event));

    // 大表情弹幕（dm_type=1）才算
    let mut big_emoticon = event.clone();
    big_emoticon.dm_type = 1;
    assert!(is_pure_emoticon(&big_emoticon));

    let aggregated = aggregate(vec![event].into_iter(), false, 3);
    assert!(!aggregated.is_empty());
}

#[test]
fn flv_demux_skips_non_audio_until_sequence_header() {
    let mut demuxer = FlvDemuxer::new();
    // 空输入不应 panic，也不产出帧
    assert!(demuxer.feed_bytes(&[]).is_empty());
    // FLV 头（9 字节）+ 空 prev tag size
    let mut header = b"FLV".to_vec();
    header.extend_from_slice(&[1, 0, 0, 0, 9, 0, 0, 0, 0]);
    assert!(demuxer.feed_bytes(&header).is_empty());
}

#[test]
fn models_keep_their_camel_case_json_contract() {
    let room: Room = serde_json::from_value(serde_json::json!({
        "id": "1",
        "roomId": 42,
        "title": "标题",
        "uname": "主播",
        "sortOrder": 0
    }))
    .unwrap();
    assert_eq!(room.room_id, 42);

    let status: LoginStatus = serde_json::from_value(serde_json::json!({
        "isLoggedIn": false,
        "account": null
    }))
    .unwrap();
    assert!(!status.is_logged_in);
}
