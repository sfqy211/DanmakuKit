//! 直播间流地址与关键帧快照的纯解析。
//!
//! 这一层只处理 Bilibili 接口返回的 JSON：请求参数、WBI 签名、凭据与 HTTP
//! 由调用方负责。桌面客户端、服务端和未来的网页后端可以共用同一份解析规则，
//! 避免各自维护 `playurl_info` 的导航路径。

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// 直播流的一条 CDN 线路。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveStreamUrlInfo {
    /// CDN 主机（含 scheme），如 `https://d1--cn-gotcha04.bilivideo.com`
    pub host: String,
    /// 鉴权查询串（含 CDN 签名参数）
    pub extra: String,
}

/// `getRoomPlayInfo` 解析后的扁平结果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveStreamInfo {
    pub current_qn: u64,
    pub accept_qn: Vec<u64>,
    pub base_url: String,
    pub url_info: Vec<LiveStreamUrlInfo>,
    /// 完整可请求 URL：`host + base_url + extra`
    pub stream_url: String,
}

/// 直播间关键帧快照。
///
/// B 站为开播房间每 5 分钟生成一张 1280×720 的静帧，作为房间列表封面；
/// 抓帧失败时可以作为降级画面。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomKeyframeInfo {
    /// 接口归一后的真实房间号（短号会被换成真实房间号）
    pub room_id: u64,
    pub title: String,
    pub is_live: bool,
    /// 关键帧图片 URL；未开播或接口未返回时为 None
    pub keyframe_url: Option<String>,
}

/// 构造 `getRoomPlayInfo` 的查询参数。
///
/// `only_audio = true` 时请求纯音频流（黑听模式，省带宽）；
/// `false` 时强制 `codec=0`（AVC/H.264），保证浏览器 MSE 能解码抓帧。
pub fn room_play_info_params(room_id: u64, only_audio: bool) -> BTreeMap<String, String> {
    BTreeMap::from([
        ("room_id".to_string(), room_id.to_string()),
        ("protocol".to_string(), "0".to_string()),
        ("format".to_string(), "0".to_string()),
        (
            "codec".to_string(),
            if only_audio { "0,1" } else { "0" }.to_string(),
        ),
        ("qn".to_string(), "150".to_string()),
        ("platform".to_string(), "web".to_string()),
        ("ptype".to_string(), "8".to_string()),
        ("dolby".to_string(), "5".to_string()),
        ("panorama".to_string(), "1".to_string()),
        (
            "only_audio".to_string(),
            if only_audio { "1" } else { "" }.to_string(),
        ),
    ])
    .into_iter()
    .filter(|(_, value)| !value.is_empty())
    .collect()
}

/// 解析 `getRoomPlayInfo` 响应。
///
/// 导航路径固定为 `data.playurl_info.playurl.stream[0].format[0].codec[0]`。
/// 调用方应先检查响应 `code`（见各端 API 客户端的 `ensure_success`）。
pub fn parse_room_play_info(response: &Value) -> Result<LiveStreamInfo, String> {
    let codec = response
        .get("data")
        .and_then(|value| value.get("playurl_info"))
        .and_then(|value| value.get("playurl"))
        .and_then(|value| value.get("stream"))
        .and_then(Value::as_array)
        .and_then(|streams| streams.first())
        .and_then(|stream| stream.get("format"))
        .and_then(Value::as_array)
        .and_then(|formats| formats.first())
        .and_then(|format| format.get("codec"))
        .and_then(Value::as_array)
        .and_then(|codecs| codecs.first())
        .ok_or_else(|| "v2 API 响应中缺少流信息".to_string())?;

    let current_qn = codec
        .get("current_qn")
        .and_then(value_as_u64)
        .unwrap_or(150);
    let accept_qn = codec
        .get("accept_qn")
        .and_then(Value::as_array)
        .map(|values| values.iter().filter_map(value_as_u64).collect())
        .unwrap_or_default();
    let base_url = codec
        .get("base_url")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let url_info: Vec<LiveStreamUrlInfo> = codec
        .get("url_info")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(|value| {
                    Some(LiveStreamUrlInfo {
                        host: value.get("host")?.as_str()?.to_string(),
                        extra: value.get("extra")?.as_str()?.to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    let stream_url = match url_info.first() {
        Some(info) => format!("{}{}{}", info.host, base_url, info.extra),
        None => base_url.clone(),
    };

    if stream_url.is_empty() {
        return Err("流信息缺少 base_url/url_info".to_string());
    }

    Ok(LiveStreamInfo {
        current_qn,
        accept_qn,
        base_url,
        url_info,
        stream_url,
    })
}

/// 解析 `Room/get_info` 响应中的关键帧字段。
pub fn parse_room_keyframe(response: &Value) -> Result<RoomKeyframeInfo, String> {
    let data = response
        .get("data")
        .ok_or_else(|| "直播间信息缺少 data 字段".to_string())?;

    let room_id = data
        .get("room_id")
        .and_then(value_as_u64)
        .ok_or_else(|| "直播间信息缺少 room_id".to_string())?;
    let is_live = data.get("live_status").and_then(Value::as_u64).unwrap_or(0) == 1;
    let keyframe_url = data
        .get("keyframe")
        .and_then(Value::as_str)
        .filter(|url| url.starts_with("http"))
        .map(ToString::to_string);

    Ok(RoomKeyframeInfo {
        room_id,
        title: data
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        is_live,
        keyframe_url,
    })
}

/// 从关键帧 URL 解析快照生成时间（Unix 秒）。
///
/// 文件名形如 `keyframe112906150018191980031uv58z.jpg`，其中前 10 位
/// `MMDDHHMMSS` 是北京时间（UTC+8）的生成时刻。解析失败返回 None。
pub fn keyframe_captured_at(keyframe_url: &str) -> Option<i64> {
    let file_name = keyframe_url.rsplit('/').next()?;
    let digits: String = file_name
        .strip_prefix("keyframe")?
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .take(10)
        .collect();
    if digits.len() != 10 {
        return None;
    }

    let month: u32 = digits[0..2].parse().ok()?;
    let day: u32 = digits[2..4].parse().ok()?;
    let hour: u32 = digits[4..6].parse().ok()?;
    let minute: u32 = digits[6..8].parse().ok()?;
    let second: u32 = digits[8..10].parse().ok()?;

    // 关键帧文件名没有年份。用「当前年份下这些字段是否合法」来判断：
    // 12 月 31 日的快照在次年 1 月 1 日读取时，文件名仍是 1231...，
    // 此时应归到上一年，而不是被当成未来的 12 月 31 日。
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs() as i64;
    let year = current_year_utc(now);
    let mut timestamp = beijing_seconds(year, month, day, hour, minute, second)?;
    if timestamp > now + 86_400 {
        timestamp = beijing_seconds(year - 1, month, day, hour, minute, second)?;
    }
    Some(timestamp)
}

/// 北京时间的日期字段 → Unix 秒。非法日期返回 None。
fn beijing_seconds(
    year: i64,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
) -> Option<i64> {
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }

    let days = days_from_civil(year, month, day)?;
    Some(days * 86_400 + hour as i64 * 3_600 + minute as i64 * 60 + second as i64 - 8 * 3_600)
}

/// 公历日期 → 1970-01-01 起的天数（Howard Hinnant 算法）。
fn days_from_civil(year: i64, month: u32, day: u32) -> Option<i64> {
    let month = month as i64;
    let day = day as i64;
    if day > days_in_month(year, month as u32) {
        return None;
    }

    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month_prime = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * month_prime + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    Some(era * 146_097 + day_of_era - 719_468)
}

fn days_in_month(year: i64, month: u32) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn is_leap_year(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// 从 Unix 秒反推 UTC 年份（仅用于关键帧文件名补年份）。
fn current_year_utc(timestamp: i64) -> i64 {
    let days = timestamp.div_euclid(86_400);
    // 反向使用 days_from_civil：以 400 年为一个周期逐步逼近。
    let mut year = 1970 + (days / 366).max(0) as i64;
    while days_from_civil(year + 1, 1, 1).is_some_and(|start| start <= days) {
        year += 1;
    }
    year
}

fn value_as_u64(value: &Value) -> Option<u64> {
    value
        .as_u64()
        .or_else(|| value.as_i64().and_then(|number| u64::try_from(number).ok()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn play_info_response() -> Value {
        json!({
            "code": 0,
            "data": {
                "room_id": 1819198003,
                "playurl_info": {
                    "playurl": {
                        "stream": [{
                            "protocol_name": "http_stream",
                            "format": [{
                                "format_name": "flv",
                                "codec": [{
                                    "codec_name": "avc",
                                    "current_qn": 10000,
                                    "accept_qn": [10000, 250, 150],
                                    "base_url": "/live-bvc/634437/live_bd4fbx.flv?",
                                    "url_info": [{
                                        "host": "https://d1--cn-gotcha04.bilivideo.com",
                                        "extra": "expires=1795907938&qn=10000&sign=abc"
                                    }]
                                }]
                            }]
                        }]
                    }
                }
            }
        })
    }

    #[test]
    fn parses_play_info_and_assembles_the_full_url() {
        let info = parse_room_play_info(&play_info_response()).expect("parse");
        assert_eq!(info.current_qn, 10000);
        assert_eq!(info.accept_qn, vec![10000, 250, 150]);
        assert_eq!(
            info.stream_url,
            "https://d1--cn-gotcha04.bilivideo.com/live-bvc/634437/live_bd4fbx.flv?expires=1795907938&qn=10000&sign=abc"
        );
        assert_eq!(
            info.url_info[0].host,
            "https://d1--cn-gotcha04.bilivideo.com"
        );
    }

    #[test]
    fn rejects_missing_stream_info() {
        let error = parse_room_play_info(&json!({ "code": 0, "data": {} })).unwrap_err();
        assert!(error.contains("流信息"));
    }

    #[test]
    fn builds_audio_and_video_query_params() {
        let audio = room_play_info_params(42, true);
        assert_eq!(audio.get("only_audio").map(String::as_str), Some("1"));
        assert_eq!(audio.get("codec").map(String::as_str), Some("0,1"));

        let video = room_play_info_params(42, false);
        assert!(!video.contains_key("only_audio"));
        assert_eq!(video.get("codec").map(String::as_str), Some("0"));
    }

    #[test]
    fn parses_keyframe_info() {
        let response = json!({
            "code": 0,
            "data": {
                "room_id": 1819198003,
                "title": "你来啦",
                "live_status": 1,
                "keyframe": "https://i0.hdslb.com/bfs/live-key-frame/keyframe112906150018191980031uv58z.jpg"
            }
        });
        let info = parse_room_keyframe(&response).expect("parse");
        assert_eq!(info.room_id, 1819198003);
        assert!(info.is_live);
        assert_eq!(
            info.keyframe_url.as_deref(),
            Some("https://i0.hdslb.com/bfs/live-key-frame/keyframe112906150018191980031uv58z.jpg")
        );
    }

    #[test]
    fn parses_keyframe_capture_time_in_beijing_time() {
        // 2026-11-29 06:15:00 UTC+8
        assert_eq!(
            keyframe_captured_at(
                "https://i0.hdslb.com/bfs/live-key-frame/keyframe112906150018191980031uv58z.jpg"
            ),
            Some(1_795_904_100)
        );
        assert_eq!(keyframe_captured_at("https://example.com/cover.jpg"), None);
        assert_eq!(
            keyframe_captured_at("https://i0.hdslb.com/bfs/live-key-frame/keyframe13290615001.jpg"),
            None
        );
    }
}
