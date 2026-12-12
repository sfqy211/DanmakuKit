//! B 站登录协议：TV 扫码、轮询、授权刷新。
//!
//! 从 DeskRadio 的 `commands/auth.rs` 抽出。这里只做 B 站协议的纯逻辑，
//! 不碰任何持久化、UI 或应用状态：
//!
//! - 扫码登录：`request_tv_qr` 拿二维码，`poll_tv_qr` 轮询状态
//! - 授权刷新：`refresh_access_token` 用 refresh_token 换新 token
//!
//! 调用方负责保存 Cookie、access_token、refresh_token，并按自己的方式
//! （客户端 SQLite、Recorder 文件、服务端数据库）管理账号列表。

use crate::bili::credential::BiliCredential;
use crate::bili::{py_quote_plus, sign_params_sorted, unix_secs, APPKEY, APPSECRET};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 建一个仅供登录使用的 HTTP 客户端。
///
/// 登录接口不需要调用方注入 client：两边 reqwest 版本不同时（Recorder 0.12、
/// 内核 0.13）`Client` 类型无法互换。`user_agent` 由调用方给，便于区分来源。
/// 不跟随重定向：登录接口都在固定域名下，跳转只会把凭据发往非预期地址。
fn login_client(user_agent: &str) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(user_agent)
        .build()
        .map_err(|error| format!("创建 HTTP 客户端失败: {error}"))
}

const TV_QR_AUTH_CODE: &str = "https://passport.bilibili.com/x/passport-tv-login/qrcode/auth_code";
const TV_QR_POLL: &str = "https://passport.bilibili.com/x/passport-tv-login/qrcode/poll";
const OAUTH_REFRESH: &str = "https://passport.bilibili.com/api/v2/oauth2/refresh_token";

/// 扫码登录第一步的返回值。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TvQrCode {
    /// 二维码内容，调用方自行渲染成图
    pub url: String,
    /// 轮询时回传的 auth_code
    pub auth_code: String,
}

/// 轮询结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum QrPollResult {
    /// 等待扫码
    Pending { message: String },
    /// 已扫码，等待手机端确认
    Scanned { message: String },
    /// 二维码过期，需要重新获取
    Expired { message: String },
    /// 登录成功
    Success(Box<LoginSuccess>),
}

/// 登录成功后的凭据集合。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginSuccess {
    /// 可直接用于后续请求的 cookie 串
    pub cookie: String,
    /// 解析后的凭据
    pub credential: BiliCredential,
    pub access_token: String,
    pub refresh_token: Option<String>,
    /// SESSDATA 的过期时间（Unix 秒），未知时为 `None`
    pub expires_at: Option<i64>,
    /// 登录账号的 UID
    pub uid: u64,
    pub username: String,
    pub avatar: Option<String>,
}

/// 授权刷新结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshedTokens {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub cookie: String,
    pub credential: BiliCredential,
    pub expires_at: Option<i64>,
}

/// 给 TV 登录请求加签。
///
/// B 站这里用 `py_quote_plus` 编码，与普通表单不同（`~` 不编码、`*` 编码）。
fn signed_form(fields: &[(&str, String)]) -> Vec<(String, String)> {
    let mut params: Vec<(&str, String)> = fields.to_vec();
    params.push(("appkey", APPKEY.to_string()));
    params.push(("ts", unix_secs().to_string()));
    let pairs: Vec<(&str, &str)> = params
        .iter()
        .map(|(key, value)| (*key, value.as_str()))
        .collect();
    let sign = sign_params_sorted(&pairs, APPSECRET);
    let mut form: Vec<(String, String)> = params
        .into_iter()
        .map(|(key, value)| (key.to_string(), value))
        .collect();
    form.push(("sign".to_string(), sign));
    form
}

fn describe(json: &Value, fallback: &str) -> String {
    json.get("data")
        .and_then(|data| data.get("message"))
        .or_else(|| json.get("message"))
        .or_else(|| json.get("msg"))
        .and_then(Value::as_str)
        .unwrap_or(fallback)
        .to_string()
}

fn api_code(json: &Value) -> i64 {
    json.get("code").and_then(Value::as_i64).unwrap_or(-1)
}

/// 第一步：申请 TV 登录二维码。
pub async fn request_tv_qr(user_agent: &str) -> Result<TvQrCode, String> {
    let client = login_client(user_agent)?;
    let form = signed_form(&[("local_id", "0".to_string())]);
    let json: Value = client
        .post(TV_QR_AUTH_CODE)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .form(&form)
        .send()
        .await
        .map_err(|error| format!("获取 TV 二维码失败: {error}"))?
        .json()
        .await
        .map_err(|error| format!("解析 TV 二维码响应失败: {error}"))?;

    if api_code(&json) != 0 {
        return Err(describe(&json, "获取 TV 二维码失败"));
    }
    let data = json
        .get("data")
        .ok_or_else(|| "TV 二维码响应缺少 data 字段".to_string())?;
    Ok(TvQrCode {
        url: data
            .get("url")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        auth_code: data
            .get("auth_code")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
    })
}

/// 第二步：轮询扫码状态。`Success` 时调用方需要保存返回的凭据。
pub async fn poll_tv_qr(user_agent: &str, auth_code: &str) -> Result<QrPollResult, String> {
    let client = login_client(user_agent)?;
    let form = signed_form(&[
        ("auth_code", auth_code.to_string()),
        ("local_id", "0".to_string()),
    ]);
    let json: Value = client
        .post(TV_QR_POLL)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .form(&form)
        .send()
        .await
        .map_err(|error| format!("轮询 TV 二维码状态失败: {error}"))?
        .json()
        .await
        .map_err(|error| format!("解析 TV 二维码轮询响应失败: {error}"))?;

    match api_code(&json) {
        0 => Ok(QrPollResult::Success(Box::new(
            login_success(&client, &json).await?,
        ))),
        86038 => Ok(QrPollResult::Expired {
            message: describe(&json, "二维码已过期"),
        }),
        86090 => Ok(QrPollResult::Scanned {
            message: describe(&json, "已扫码，等待确认"),
        }),
        _ => Ok(QrPollResult::Pending {
            message: describe(&json, "等待扫码"),
        }),
    }
}

/// 从成功响应里提取 cookie 与账号信息，并验证登录态。
async fn login_success(client: &reqwest::Client, json: &Value) -> Result<LoginSuccess, String> {
    let data = json
        .get("data")
        .ok_or_else(|| "TV 登录响应缺少 data 字段".to_string())?;
    let access_token = data
        .get("access_token")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    if access_token.is_empty() {
        return Err("TV 登录响应缺少 access_token".to_string());
    }
    let refresh_token = data
        .get("refresh_token")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string);

    let cookies = data
        .get("cookie_info")
        .and_then(|info| info.get("cookies"))
        .and_then(Value::as_array)
        .ok_or_else(|| "TV 登录响应缺少 cookie_info，请重试".to_string())?;

    let expires_at = cookies
        .iter()
        .find(|cookie| cookie.get("name").and_then(Value::as_str) == Some("SESSDATA"))
        .and_then(|cookie| cookie.get("expires"))
        .and_then(Value::as_i64)
        .filter(|expires| *expires > 0);

    let cookie = cookies
        .iter()
        .filter_map(|cookie| {
            let name = cookie.get("name")?.as_str()?;
            let value = cookie.get("value")?.as_str()?;
            Some(format!("{name}={value}"))
        })
        .collect::<Vec<_>>()
        .join("; ");
    if cookie.is_empty() {
        return Err("TV 登录响应中的 cookie 为空".to_string());
    }

    let mut credential = BiliCredential::from_cookie_str(&cookie);
    credential.access_key = Some(access_token.clone());
    crate::bili::buvid::ensure_buvid(&mut credential);

    // 用 cookie 查一次 nav，确认登录态并拿到 uid / 昵称 / 头像。
    let uid = credential
        .dede_user_id
        .as_deref()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);
    let (username, avatar) = fetch_account_profile(client, &credential, uid).await;

    Ok(LoginSuccess {
        cookie,
        credential,
        access_token,
        refresh_token,
        expires_at,
        uid,
        username,
        avatar,
    })
}

/// 用凭据查 `nav`，返回昵称与头像。查询失败时不阻断登录。
async fn fetch_account_profile(
    client: &reqwest::Client,
    credential: &BiliCredential,
    uid: u64,
) -> (String, Option<String>) {
    let fallback = if uid > 0 {
        format!("账号 {uid}")
    } else {
        "Bilibili 用户".to_string()
    };
    let api = crate::bili::api::BiliApiClient::new(
        client.clone(),
        Some(credential.clone()),
        Default::default(),
    );
    let Ok(nav) = api.nav().await else {
        return (fallback, None);
    };
    let username = nav
        .uname
        .filter(|name| !name.is_empty())
        .unwrap_or(fallback);
    (username, nav.face.filter(|face| !face.is_empty()))
}

/// 用 refresh_token 换新的 access_token 与 cookie。
///
/// 注意签名方式与 TV 登录不同：这里直接拼接 `key=value`，不做 URL 编码。
pub async fn refresh_access_token(
    user_agent: &str,
    access_token: &str,
    refresh_token: &str,
) -> Result<RefreshedTokens, String> {
    let client = login_client(user_agent)?;
    let mut params = vec![
        ("access_key".to_string(), access_token.to_string()),
        ("appkey".to_string(), APPKEY.to_string()),
        ("refresh_token".to_string(), refresh_token.to_string()),
        ("ts".to_string(), unix_secs().to_string()),
    ];
    params.sort_by(|a, b| a.0.cmp(&b.0));
    let sign_query = params
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("&");
    let sign = {
        use md5::Digest;
        format!(
            "{:x}",
            md5::Md5::digest(format!("{sign_query}{APPSECRET}").as_bytes())
        )
    };
    params.push(("sign".to_string(), sign));

    let json: Value = client
        .post(OAUTH_REFRESH)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .form(&params)
        .send()
        .await
        .map_err(|error| format!("刷新授权请求失败: {error}"))?
        .json()
        .await
        .map_err(|error| format!("解析刷新授权响应失败: {error}"))?;

    if api_code(&json) != 0 {
        return Err(format!(
            "刷新授权失败 (code={}): {}",
            api_code(&json),
            describe(&json, "未知错误")
        ));
    }
    let data = json
        .get("data")
        .ok_or_else(|| "刷新授权响应缺少 data 字段".to_string())?;
    let token_info = data.get("token_info").unwrap_or(data);
    let new_access_token = token_info
        .get("access_token")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    if new_access_token.is_empty() {
        return Err("刷新授权响应中未返回有效的 access_token".to_string());
    }
    let new_refresh_token = token_info
        .get("refresh_token")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string);

    let cookies = data
        .get("cookie_info")
        .and_then(|info| info.get("cookies"))
        .and_then(Value::as_array)
        .ok_or_else(|| "刷新授权响应缺少 cookie_info".to_string())?;
    let expires_at = cookies
        .iter()
        .find(|cookie| cookie.get("name").and_then(Value::as_str) == Some("SESSDATA"))
        .and_then(|cookie| cookie.get("expires"))
        .and_then(Value::as_i64)
        .filter(|expires| *expires > 0);
    let cookie = cookies
        .iter()
        .filter_map(|cookie| {
            let name = cookie.get("name")?.as_str()?;
            let value = cookie.get("value")?.as_str()?;
            Some(format!("{name}={value}"))
        })
        .collect::<Vec<_>>()
        .join("; ");
    if cookie.is_empty() {
        return Err("刷新授权响应中的 cookie 为空".to_string());
    }

    let mut credential = BiliCredential::from_cookie_str(&cookie);
    credential.access_key = Some(new_access_token.clone());
    crate::bili::buvid::ensure_buvid(&mut credential);

    Ok(RefreshedTokens {
        access_token: new_access_token,
        refresh_token: new_refresh_token,
        cookie,
        credential,
        expires_at,
    })
}

/// 拼一个完整的、可直接放进 `Cookie:` 头的字符串（含 buvid 兜底）。
pub fn cookie_header(credential: &BiliCredential) -> String {
    let mut credential = credential.clone();
    crate::bili::buvid::ensure_buvid(&mut credential);
    credential.cookie_header()
}

/// 供调用方生成 `key=value` 形式的表单，编码规则与 B 站一致。
pub fn encode_form_value(value: &str) -> String {
    py_quote_plus(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_form_contains_appkey_ts_and_sign() {
        let form = signed_form(&[("local_id", "0".to_string())]);
        let keys: Vec<&str> = form.iter().map(|(key, _)| key.as_str()).collect();
        assert!(keys.contains(&"appkey"));
        assert!(keys.contains(&"ts"));
        assert!(keys.contains(&"sign"));
        let sign = form.iter().find(|(key, _)| key == "sign").unwrap();
        assert_eq!(sign.1.len(), 32, "MD5 签名应为 32 位 hex");
    }

    #[test]
    fn signed_form_is_sorted_before_sign() {
        // 同一秒内两次调用的签名应一致（ts 相同），顺序不影响结果
        let first = signed_form(&[("a", "1".to_string()), ("b", "2".to_string())]);
        let first_sign = first.iter().find(|(k, _)| k == "sign").unwrap().1.clone();
        let second = signed_form(&[("b", "2".to_string()), ("a", "1".to_string())]);
        let second_sign = second.iter().find(|(k, _)| k == "sign").unwrap().1.clone();
        assert_eq!(first_sign, second_sign);
    }

    #[test]
    fn cookie_header_adds_buvid_when_missing() {
        let credential = BiliCredential::from_cookie_str("SESSDATA=abc; bili_jct=def");
        let header = cookie_header(&credential);
        assert!(header.contains("SESSDATA=abc"));
        assert!(header.contains("buvid3="), "缺少 buvid3 时应自动补一个");
    }
}
