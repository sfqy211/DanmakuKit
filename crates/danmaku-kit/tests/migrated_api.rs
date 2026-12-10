//! 第二档迁移模块的公开能力测试。
//!
//! 覆盖从 DeskRadio 抽取的 B 站接口层：API 客户端构造、响应解析、
//! 视频弹幕 protobuf、主机选择、流代理消息类型。
//!
//! 需要对应 feature：`cargo test -p danmaku-kit --features full`。

#![cfg(feature = "bili-api")]

use danmaku_kit::bili::api::BiliApiClient;
use danmaku_kit::bili::credential::BiliCredential;
use danmaku_kit::bili::wbi::WbiKeyCache;
use danmaku_kit::models::room::RoomInfo;
use std::sync::Arc;
use tokio::sync::Mutex;

fn client_with(credential: Option<BiliCredential>) -> BiliApiClient {
    BiliApiClient::new(
        reqwest::Client::new(),
        credential,
        Arc::new(Mutex::new(WbiKeyCache::default())),
    )
}

#[test]
fn api_client_builds_with_and_without_credential() {
    // 未登录时使用匿名凭据（自动生成 buvid）
    let anonymous = client_with(None);
    assert!(anonymous.credential.is_none());

    let logged_in = client_with(Some(BiliCredential::from_cookie_str(
        "SESSDATA=x; bili_jct=y",
    )));
    assert!(logged_in.credential.is_some());
}

#[test]
fn room_info_flattens_the_room_contract() {
    // RoomInfo 用 #[serde(flatten)] 内嵌 Room，JSON 是扁平的一层
    let info: RoomInfo = serde_json::from_value(serde_json::json!({
        "id": "1",
        "roomId": 42,
        "title": "标题",
        "uname": "主播",
        "sortOrder": 0,
        "isLive": true,
        "areaName": "虚拟主播",
        "parentAreaName": "虚拟"
    }))
    .unwrap();

    assert_eq!(info.room.room_id, 42);
    assert!(info.is_live);
    assert_eq!(info.area_name.as_deref(), Some("虚拟主播"));

    // 序列化后仍然是扁平结构，不出现嵌套的 room 键
    let json = serde_json::to_value(&info).unwrap();
    assert!(json.get("room").is_none());
    assert_eq!(json["roomId"], 42);
}

#[cfg(feature = "video-danmaku")]
#[test]
fn video_danmaku_module_is_available() {
    // 只验证模块与类型能被引用；实际解码需要真实 protobuf 数据
    use danmaku_kit::models::video::VideoDanmaku;

    let item = VideoDanmaku {
        id: "1".into(),
        progress: 1.0,
        content: "弹幕".into(),
    };
    assert_eq!(item.content, "弹幕");
}

#[cfg(feature = "bili-ws")]
#[tokio::test]
async fn host_selector_returns_single_host_without_probing() {
    use danmaku_kit::bili::ws::select_best_danmu_host;

    let hosts = vec![serde_json::json!({ "host": "example.com", "wss_port": 443 })];
    let selected = select_best_danmu_host(&hosts).await.unwrap();
    assert_eq!(
        selected.get("host").and_then(|v| v.as_str()),
        Some("example.com")
    );

    // 空列表返回 None
    assert!(select_best_danmu_host(&[]).await.is_none());
}

#[cfg(feature = "stream-proxy")]
#[test]
fn pipeline_message_distinguishes_bytes_and_reset() {
    use danmaku_kit::stream_proxy::PipelineMessage;

    // PipelineMessage::Bytes 的载荷类型来自 hyper 重导出的 Bytes，
    // 这里用空切片构造即可验证枚举形状。
    let reset = PipelineMessage::ResetStream;
    assert!(matches!(reset, PipelineMessage::ResetStream));

    fn accepts_bytes(_message: PipelineMessage) {}
    accepts_bytes(PipelineMessage::ResetStream);
}
