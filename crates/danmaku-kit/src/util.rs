//! 解析器共用的辅助规则。
//!
//! 移植自 `@laplace.live/chat-sdk` 的 `utils/`（Apache-2.0），保持相同的数值语义，
//! 使同一份 B 站数据在本仓库与 LAPLACE Chat 得到一致的 id、uid 与时长。

use serde_json::Value;

/// cyrb53（bryc, public domain）：53 位字符串哈希。
///
/// 与上游逐位一致——匿名 uid 会落库用于去重，改动会导致历史记录对不上。
fn cyrb53(text: &str) -> u64 {
    let mut h1: u32 = 0xdead_beef;
    let mut h2: u32 = 0x41c6_ce57;
    for unit in text.encode_utf16() {
        let ch = u32::from(unit);
        h1 = (h1 ^ ch).wrapping_mul(2_654_435_761);
        h2 = (h2 ^ ch).wrapping_mul(1_597_334_677);
    }
    h1 = (h1 ^ (h1 >> 16)).wrapping_mul(2_246_822_507);
    h1 ^= (h2 ^ (h2 >> 13)).wrapping_mul(3_266_489_909);
    h2 = (h2 ^ (h2 >> 16)).wrapping_mul(2_246_822_507);
    h2 ^= (h1 ^ (h1 >> 13)).wrapping_mul(3_266_489_909);
    4_294_967_296 * u64::from(2_097_151 & h2) + u64::from(h1)
}

/// 把匿名房间的 `anon_uid`（`RA_…`）映射为稳定的负数 uid，
/// 既不与真实 uid（>0）冲突，也不与未知 uid（0）冲突。
///
/// **哈希不可更改**：它参与历史数据去重。
pub fn generate_anon_uid(anon_uid: &str) -> i64 {
    let hash = cyrb53(anon_uid);
    let hash = if hash == 0 { 1 } else { hash };
    -(hash as i64)
}

/// `uid` 是否由 [`generate_anon_uid`] 派生。负数 uid 仅限本地存储与去重，
/// 不可回传给 B 站接口。
pub fn is_anon_uid(uid: i64) -> bool {
    uid < 0
}

/// 从 `uinfo.anon` 读出匿名信息；非匿名房间返回 `None`。
pub fn get_anon_info(uinfo: &Value) -> Option<AnonInfo> {
    let anon = uinfo.get("anon")?;
    if !anon.is_object() {
        return None;
    }
    let anon_uid = anon.get("anon_uid")?.as_str()?;
    if anon_uid.is_empty() {
        return None;
    }
    Some(AnonInfo {
        kind: anon.get("type").and_then(Value::as_u64).unwrap_or(0) as u32,
        anon_uid: anon_uid.to_string(),
        anon_key_ver: anon
            .get("anon_key_ver")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        uinfo_cipher: anon
            .get("uinfo_cipher")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        masked: anon.get("masked").and_then(Value::as_bool).unwrap_or(false),
    })
}

/// 匿名房间的观众标识。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnonInfo {
    pub kind: u32,
    pub anon_uid: String,
    pub anon_key_ver: String,
    pub uinfo_cipher: String,
    pub masked: bool,
}

/// 真实 uid 优先；为 0 时退回 `uinfo.anon` 派生的负数 uid；都没有则为 0。
pub fn resolve_uid(uid: u64, uinfo: Option<&Value>) -> i64 {
    if uid > 0 {
        return uid as i64;
    }
    uinfo
        .and_then(get_anon_info)
        .map(|anon| generate_anon_uid(&anon.anon_uid))
        .unwrap_or(0)
}

/// 统一把 URL 提升到 HTTPS（主要用于头像）；非法输入返回空串。
pub fn enforce_https(url: Option<&str>) -> String {
    url.unwrap_or_default().replace("http:", "https:")
}

/// 归一化图片外链：去掉首尾空白，`//` 与 `http://` 提升到 `https://`。
/// 空串、含控制字符或不是 http(s) 地址的值返回 `None`。
pub fn normalize_media_url(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    let url = if let Some(rest) = trimmed.strip_prefix("//") {
        format!("https://{rest}")
    } else if let Some(rest) = trimmed.strip_prefix("http://") {
        format!("https://{rest}")
    } else {
        trimmed.to_string()
    };
    if url.starts_with("https://") && !url.chars().any(char::is_control) {
        Some(url)
    } else {
        None
    }
}

/// 按金额（人民币元）推导礼物/大航海特效时长（秒）。
pub fn duration_by_price(price: f64) -> u64 {
    if price > 0.0 && price < 1.0 {
        4
    } else if (1.0..5.0).contains(&price) {
        6
    } else if (5.0..10.0).contains(&price) {
        10
    } else if (10.0..15.0).contains(&price) {
        20
    } else if (15.0..30.0).contains(&price) {
        30
    } else if (30.0..50.0).contains(&price) {
        60
    } else if (50.0..100.0).contains(&price) {
        120
    } else if (100.0..500.0).contains(&price) {
        300
    } else if (500.0..1000.0).contains(&price) {
        1800
    } else if (1000.0..2000.0).contains(&price) {
        3600
    } else if (2000.0..5000.0).contains(&price) {
        7200
    } else if (5000.0..10000.0).contains(&price) {
        10800
    } else if (10000.0..20000.0).contains(&price) {
        14400
    } else if price >= 20000.0 {
        18000
    } else {
        30
    }
}

/// 大航海等级 → 名称与价格（金瓜子，1000 = ¥1）。
pub fn guard_info(level: u64) -> (&'static str, u64) {
    match level {
        1 => ("总督", 19_998_000),
        2 => ("提督", 1_998_000),
        3 => ("舰长", 138_000),
        _ => ("", 0),
    }
}

/// 从 `uinfo.medal.guard_icon` 的图片 hash 判断千舰图标，命中返回 2。
///
/// 大航海图标只区分是否千舰，不区分万舰。
pub fn perk_level_from_guard_icon(url: &str) -> Option<u8> {
    const HASHES: [&str; 3] = [
        "fd26e0053f3d24672ffdabcb1f6d2545e26b1e33.png",
        "7cb7dfb5a2e652eb939585ddfd269238868cc5de.png",
        "ffcd832b5d7b84ea851cb8156ec0a71940439511.png",
    ];
    HASHES.iter().any(|hash| url.ends_with(hash)).then_some(2)
}

/// 开放平台的 `open_id` 转数字 uid；为空时使用 `fallback`。
///
/// 只做字符替换与截断，不保证全局唯一——上游注释说明其碰撞测试在
/// laplace-heartbeater 中单独维护。
pub fn generate_laplace_uid(open_id: Option<&str>, fallback: u64) -> u64 {
    let Some(open_id) = open_id.filter(|value| !value.is_empty()) else {
        return fallback;
    };
    let mapped: String = open_id
        .chars()
        .map(|ch| match ch {
            'a' => '9',
            'b' => '8',
            'c' => '7',
            'd' => '6',
            'e' => '5',
            'f' => '4',
            other => other,
        })
        .collect();
    let digits = if mapped.len() > 16 {
        &mapped[..15]
    } else {
        mapped.as_str()
    };
    digits.parse::<u64>().unwrap_or(fallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anon_uid_is_stable_and_negative() {
        let first = generate_anon_uid("RA_Xinm3W15txfNr7MfT8TouDYFbqh1c4FiPccd1GArb9e");
        let second = generate_anon_uid("RA_Xinm3W15txfNr7MfT8TouDYFbqh1c4FiPccd1GArb9e");
        assert_eq!(first, second);
        assert!(is_anon_uid(first));
        assert_ne!(
            first,
            generate_anon_uid("RA_other"),
            "不同 anon_uid 应得到不同 uid"
        );
    }

    #[test]
    fn resolve_uid_prefers_real_uid_then_anon() {
        assert_eq!(resolve_uid(42, None), 42);
        let uinfo = serde_json::json!({ "anon": { "anon_uid": "RA_x" } });
        assert!(is_anon_uid(resolve_uid(0, Some(&uinfo))));
        assert_eq!(resolve_uid(0, None), 0);
    }

    #[test]
    fn enforce_https_promotes_http_only() {
        assert_eq!(
            enforce_https(Some("http://i0.hdslb.com/a.png")),
            "https://i0.hdslb.com/a.png"
        );
        assert_eq!(enforce_https(None), "");
    }

    #[test]
    fn normalize_media_url_accepts_only_http_links() {
        assert_eq!(
            normalize_media_url(" https://i0.hdslb.com/bfs/live/cover.jpg "),
            Some("https://i0.hdslb.com/bfs/live/cover.jpg".to_string())
        );
        assert_eq!(
            normalize_media_url("//i1.hdslb.com/bfs/face/a.jpg"),
            Some("https://i1.hdslb.com/bfs/face/a.jpg".to_string())
        );
        assert_eq!(
            normalize_media_url("http://i1.hdslb.com/bfs/face/a.jpg"),
            Some("https://i1.hdslb.com/bfs/face/a.jpg".to_string())
        );
        assert_eq!(normalize_media_url(""), None);
        assert_eq!(normalize_media_url("   "), None);
        assert_eq!(normalize_media_url("javascript:alert(1)"), None);
        assert_eq!(
            normalize_media_url("https://x/a.jpg\n"),
            Some("https://x/a.jpg".to_string())
        );
        assert_eq!(normalize_media_url("https://x/a\nb.jpg"), None);
    }

    #[test]
    fn duration_matches_upstream_buckets() {
        assert_eq!(duration_by_price(0.5), 4);
        assert_eq!(duration_by_price(1.0), 6);
        assert_eq!(duration_by_price(30.0), 60);
        assert_eq!(duration_by_price(100.0), 300);
        assert_eq!(duration_by_price(20_000.0), 18_000);
        assert_eq!(duration_by_price(0.0), 30);
    }

    #[test]
    fn laplace_uid_maps_open_id_and_falls_back() {
        assert_eq!(generate_laplace_uid(Some("123"), 7), 123);
        assert_eq!(generate_laplace_uid(None, 7), 7);
        assert_eq!(generate_laplace_uid(Some(""), 7), 7);
    }

    #[test]
    fn thousand_guard_icon_is_detected() {
        assert_eq!(
            perk_level_from_guard_icon(
                "https://i0.hdslb.com/bfs/live/fd26e0053f3d24672ffdabcb1f6d2545e26b1e33.png"
            ),
            Some(2)
        );
        assert_eq!(perk_level_from_guard_icon("https://x/other.png"), None);
    }
}
