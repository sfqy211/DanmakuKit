use crate::bili::credential::BiliCredential;
use crate::bili::wbi::{extract_wbi_key_from_url, sign_wbi, WbiKeyCache, WbiKeys};
use crate::models::account::LoginStatus;
use crate::models::gift::{GiftBagItem, GiftConfig, WalletInfo};
use crate::models::response::BiliResponse;
use crate::models::room::{
    Emoticon, EmoticonPackage, LiveStatusInfo, Room, RoomInfo, SearchRoomResult,
};
use crate::models::stream::{StreamInfo, UrlInfo};
use regex::Regex;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex as StdMutex, OnceLock};
use tokio::sync::Mutex;

/// 限频基础退避时长：首次命中 412/429 后静默 2 分钟，给出足够的风控冷静期。
const RATE_LIMIT_BASE_BACKOFF_SECS: u64 = 120;
/// 连续命中时的退避上限（15 分钟）。
const RATE_LIMIT_MAX_BACKOFF_SECS: u64 = 900;

/// 接口限频退避闸门（HTTP 412 / 业务码 -412 / HTTP 429）。
///
/// B 站风控按 IP 生效，同一进程内的所有 `BiliApiClient` 共享同一个闸门：
/// 命中限频后，在退避窗口内对同一接口直接短路返回、不再发网络请求，
/// 避免定时轮询/补取头像不断触发 412 把封禁续上。
#[derive(Debug, Default)]
pub struct RateLimitGate {
    states: StdMutex<std::collections::HashMap<String, BackoffState>>,
}

#[derive(Debug, Clone, Copy)]
struct BackoffState {
    until_secs: u64,
    strikes: u32,
}

impl RateLimitGate {
    pub fn new() -> Self {
        Self::default()
    }

    /// 距解除退避还剩多少秒；`None` 表示当前允许请求。
    pub fn remaining_secs(&self, key: &str) -> Option<u64> {
        self.remaining_secs_at(key, super::unix_secs())
    }

    fn remaining_secs_at(&self, key: &str, now: u64) -> Option<u64> {
        let states = self
            .states
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let state = states.get(key)?;
        let remaining = state.until_secs.saturating_sub(now);
        (remaining > 0).then_some(remaining)
    }

    /// 记录一次限频命中，返回本次退避秒数。
    /// 连续命中按 2 倍递增（120s → 240s → 480s → 900s 封顶）。
    pub fn record_rate_limit(&self, key: &str) -> u64 {
        self.record_rate_limit_at(key, super::unix_secs())
    }

    fn record_rate_limit_at(&self, key: &str, now: u64) -> u64 {
        let mut states = self
            .states
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let state = states.entry(key.to_string()).or_insert(BackoffState {
            until_secs: 0,
            strikes: 0,
        });
        // 退避窗口内并发返回的 412 属于同一次风控：沿用当前窗口，不重复加倍
        if state.until_secs > now {
            return state.until_secs - now;
        }
        state.strikes = state.strikes.saturating_add(1);
        let backoff = RATE_LIMIT_BASE_BACKOFF_SECS
            .saturating_mul(1u64 << (state.strikes - 1).min(3))
            .min(RATE_LIMIT_MAX_BACKOFF_SECS);
        state.until_secs = now.saturating_add(backoff);
        backoff
    }

    /// 接口恢复正常后清除该接口的退避记录与连续命中计数。
    pub fn record_success(&self, key: &str) {
        let mut states = self
            .states
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        states.remove(key);
    }
}

/// 进程级共享闸门：B 站按 IP 限频，同一进程里多次新建的客户端必须共用退避状态。
fn rate_limit_gate() -> &'static RateLimitGate {
    static GATE: OnceLock<RateLimitGate> = OnceLock::new();
    GATE.get_or_init(RateLimitGate::new)
}

/// 退避键：同一接口不同 query 共享配额（只去掉 query 与 fragment）。
fn rate_limit_key(url: &str) -> &str {
    url.split(['?', '#']).next().unwrap_or(url)
}

fn is_rate_limit_status(status: reqwest::StatusCode) -> bool {
    status == reqwest::StatusCode::PRECONDITION_FAILED
        || status == reqwest::StatusCode::TOO_MANY_REQUESTS
}

#[derive(Clone)]
pub struct BiliApiClient {
    pub client: reqwest::Client,
    pub credential: Option<BiliCredential>,
    pub wbi_cache: Arc<Mutex<WbiKeyCache>>,
    /// 匿名凭据缓存，确保同一客户端实例使用相同的 buvid3
    anonymous_credential: BiliCredential,
}

impl BiliApiClient {
    pub fn new(
        client: reqwest::Client,
        credential: Option<BiliCredential>,
        wbi_cache: Arc<Mutex<WbiKeyCache>>,
    ) -> Self {
        Self {
            client,
            credential,
            wbi_cache,
            anonymous_credential: BiliCredential::anonymous(),
        }
    }

    /// 用内置 HTTP 客户端建实例。
    ///
    /// 调用方不必引入 `reqwest`：客户端版本由本 crate 固定，避免依赖图里出现
    /// 两个 reqwest 版本导致 `Client` 类型不兼容。`user_agent` 用于区分调用方。
    ///
    /// 不跟随重定向：B 站接口都在固定域名下，跟随跳转只会把带 Cookie 的请求
    /// 送到非预期地址。
    pub fn with_defaults(
        credential: Option<BiliCredential>,
        user_agent: &str,
    ) -> Result<Self, String> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(20))
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(user_agent)
            .build()
            .map_err(|error| format!("创建 HTTP 客户端失败: {error}"))?;
        Ok(Self::new(
            client,
            credential,
            Arc::new(Mutex::new(WbiKeyCache::default())),
        ))
    }

    /// 获取有效凭据（优先使用已登录凭据，否则使用匿名凭据）
    fn effective_credential(&self) -> &BiliCredential {
        self.credential
            .as_ref()
            .unwrap_or(&self.anonymous_credential)
    }

    /// 获取账号信息与 WBI 密钥。
    ///
    /// 匿名（未登录）访问时 B 站返回 `code: -101`（账号未登录），但响应里的
    /// `data.wbi_img` 依然是有效密钥。`is_login = false` 是正常结果，不能把
    /// `-101` 当作接口失败——否则匿名获取 WBI 密钥、进而拉取弹幕服务器信息
    /// （`getDanmuInfo`）会全部失败，弹幕 WebSocket 无限重连。
    pub async fn nav(&self) -> Result<NavInfo, String> {
        let response = self
            .get_json("https://api.bilibili.com/x/web-interface/nav", None)
            .await?;

        let code = response.get("code").and_then(Value::as_i64).unwrap_or(-1);
        if code != 0 && code != -101 {
            ensure_success(&response)?;
        }
        let nav = parse_nav_response(&response)?;
        {
            let mut cache = self.wbi_cache.lock().await;
            cache.store(nav.wbi_keys.clone());
        }
        Ok(nav)
    }

    pub async fn get_or_fetch_wbi_keys(&self) -> Result<WbiKeys, String> {
        if let Some(keys) = self.wbi_cache.lock().await.get_if_fresh() {
            return Ok(keys);
        }

        Ok(self.nav().await?.wbi_keys)
    }

    pub async fn get_room_info(&self, room_id: u64) -> Result<RoomInfo, String> {
        self.get_room_info_ex(room_id, true).await
    }

    /// `fetch_author=false` 时跳过"按 uid 补取主播名/头像"的额外请求：
    /// 刷新已保存房间时，库里已有头像就不必再打状态接口，减少突发请求（该接口
    /// 在突发时会静默降级返回空 face/uname，正是头像被清空的根因）。
    pub async fn get_room_info_ex(
        &self,
        room_id: u64,
        fetch_author: bool,
    ) -> Result<RoomInfo, String> {
        let response = self
            .get_json(
                "https://api.live.bilibili.com/room/v1/Room/get_info",
                Some(BTreeMap::from([(
                    "room_id".to_string(),
                    room_id.to_string(),
                )])),
            )
            .await?;

        ensure_success(&response)?;
        let data = response
            .get("data")
            .ok_or_else(|| "直播间信息缺少 data 字段".to_string())?;

        let actual_room_id = data
            .get("room_id")
            .and_then(value_as_u64)
            .unwrap_or(room_id);
        let uid = data.get("uid").and_then(value_as_u64);

        let mut uname = data
            .get("uname")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let mut avatar = media_url(data, &["face", "avatar"]);

        // /room/v1/Room/get_info 不返回 uname 和头像，通过 uid 补充获取
        if fetch_author && (uname.is_empty() || avatar.is_none()) {
            if let Some(uid) = uid {
                let (fetched_name, fetched_avatar) = self.fetch_user_info(uid).await;
                if uname.is_empty() {
                    uname = fetched_name.unwrap_or_default();
                }
                // fetch_user_info 已把空串归一为 None；这里只接受有效值
                avatar = avatar.or(fetched_avatar);
            }
        }

        Ok(RoomInfo {
            room: Room {
                id: actual_room_id.to_string(),
                room_id: actual_room_id,
                uid,
                title: data
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                uname,
                sort_order: 0,
                last_live_start: None,
                cover: media_url(
                    data,
                    &["user_cover", "cover", "cover_from_user", "keyframe"],
                ),
                avatar,
            },
            area_name: data
                .get("area_name")
                .or_else(|| data.get("area_v2_name"))
                .and_then(Value::as_str)
                .map(ToString::to_string),
            parent_area_name: data
                .get("parent_area_name")
                .or_else(|| data.get("area_v2_parent_name"))
                .and_then(Value::as_str)
                .map(ToString::to_string),
            description: data
                .get("description")
                .and_then(Value::as_str)
                .map(ToString::to_string),
            is_live: data.get("live_status").and_then(Value::as_u64).unwrap_or(0) == 1,
        })
    }

    pub async fn get_danmu_info(&self, room_id: u64) -> Result<Value, String> {
        let keys = self.get_or_fetch_wbi_keys().await?;
        let signed = sign_wbi(
            BTreeMap::from([("id".to_string(), room_id.to_string())]),
            &keys.mixin_key(),
        );

        let response = self
            .get_json(
                "https://api.live.bilibili.com/xlive/web-room/v1/index/getDanmuInfo",
                Some(signed),
            )
            .await?;

        ensure_success(&response)?;
        Ok(response)
    }

    pub async fn resolve_room_by_uid(&self, uid: u64) -> Result<SearchRoomResult, String> {
        let primary = self
            .get_json(
                "https://api.live.bilibili.com/room/v1/Room/get_status_info_by_uids",
                Some(BTreeMap::from([("uids[]".to_string(), uid.to_string())])),
            )
            .await
            .and_then(|response| {
                ensure_success(&response)?;
                response
                    .get("data")
                    .and_then(|data| data.get(uid.to_string()))
                    .cloned()
                    .ok_or_else(|| "未找到该 UID 对应的直播间".to_string())
            });

        let entry = match primary {
            Ok(entry) => entry,
            Err(error) => {
                log::debug!("[room] 按 UID 查询直播间主接口失败，改用备用接口: {error}");
                return self.resolve_room_by_uid_fallback(uid).await;
            }
        };

        Ok(SearchRoomResult {
            room_id: entry
                .get("room_id")
                .and_then(value_as_u64)
                .unwrap_or_default(),
            uid: entry.get("uid").and_then(Value::as_u64),
            uname: entry
                .get("uname")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            title: entry
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            cover: media_url(
                &entry,
                &["cover_from_user", "cover", "user_cover", "keyframe"],
            ),
            avatar: media_url(&entry, &["face", "avatar"]),
            is_live: entry
                .get("live_status")
                .and_then(Value::as_u64)
                .unwrap_or(0)
                == 1,
        })
    }

    /// `resolve_room_by_uid` 的备用路径：主播信息接口拿 room_id + 昵称/头像，
    /// 再用 `get_info` 补直播间标题与开播状态。
    async fn resolve_room_by_uid_fallback(&self, uid: u64) -> Result<SearchRoomResult, String> {
        let master = self
            .fetch_master_info(uid)
            .await
            .ok_or_else(|| "未找到该 UID 对应的直播间".to_string())?;
        let room_id = master
            .room_id
            .ok_or_else(|| "未找到该 UID 对应的直播间".to_string())?;
        let mut info = self.get_room_info_ex(room_id, false).await?;
        if info.room.uid.is_none() {
            info.room.uid = Some(uid);
        }
        if info.room.uname.is_empty() {
            info.room.uname = master.uname.unwrap_or_default();
        }
        if info.room.avatar.is_none() {
            info.room.avatar = master.avatar;
        }
        Ok(SearchRoomResult::from(info))
    }

    /// 批量查询多个 UID 的直播状态
    ///
    /// 返回 `HashMap<uid, LiveStatusInfo>`，未查到的 UID 不包含在结果中。
    pub async fn get_rooms_live_status(
        &self,
        uids: &[u64],
    ) -> Result<std::collections::HashMap<u64, LiveStatusInfo>, String> {
        if uids.is_empty() {
            return Ok(std::collections::HashMap::new());
        }

        // BTreeMap 不支持重复 key，手动拼接 uids[] 参数
        let query = uids
            .iter()
            .map(|uid| format!("uids[]={uid}"))
            .collect::<Vec<_>>()
            .join("&");
        let url =
            format!("https://api.live.bilibili.com/room/v1/Room/get_status_info_by_uids?{query}");

        let primary = self.get_json(&url, None).await.and_then(|response| {
            ensure_success(&response)?;
            response
                .get("data")
                .and_then(Value::as_object)
                .cloned()
                .ok_or_else(|| "get_status_info_by_uids 响应缺少 data".to_string())
        });

        let data = match primary {
            Ok(data) => data,
            Err(error) => {
                log::debug!("[room] 批量开播状态主接口失败，改用备用接口: {error}");
                return self.fallback_rooms_live_status(uids).await;
            }
        };

        let mut result = std::collections::HashMap::new();
        for (uid_str, entry) in &data {
            if let Ok(uid) = uid_str.parse::<u64>() {
                let is_live = entry
                    .get("live_status")
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
                    == 1;
                let title = entry
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                // 本次开播时间（秒级时间戳）；未开播/轮播时接口返回 0
                let live_start_time = entry
                    .get("live_time")
                    .and_then(Value::as_i64)
                    .filter(|t| *t > 0);
                result.insert(
                    uid,
                    LiveStatusInfo {
                        is_live,
                        title,
                        live_start_time,
                    },
                );
            }
        }

        // 主接口偶发只返回部分 uid（限频降级），缺失的交给备用接口补齐
        let missing: Vec<u64> = uids
            .iter()
            .copied()
            .filter(|uid| !result.contains_key(uid))
            .collect();
        if !missing.is_empty() {
            match self.fallback_rooms_live_status(&missing).await {
                Ok(fallback) => result.extend(fallback),
                Err(error) => {
                    log::warn!("[room] 备用开播状态接口未补齐缺失 uid: {error}");
                }
            }
        }

        Ok(result)
    }

    /// 开播状态备用路径：优先 `getRoomBaseInfo` 批量查询，仍缺失时逐个
    /// `getRoomInfoOld?mid=` 兜底（不含开播时间）。
    async fn fallback_rooms_live_status(
        &self,
        uids: &[u64],
    ) -> Result<std::collections::HashMap<u64, LiveStatusInfo>, String> {
        let mut result = std::collections::HashMap::new();
        let mut last_error = None;

        match self.fetch_room_base_infos(uids).await {
            Ok(entries) => {
                for (uid, entry) in entries {
                    result.insert(
                        uid,
                        LiveStatusInfo {
                            is_live: entry.get("live_status").and_then(value_as_u64).unwrap_or(0)
                                == 1,
                            title: entry
                                .get("title")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string(),
                            live_start_time: parse_live_start_time(&entry),
                        },
                    );
                }
            }
            Err(error) => {
                log::warn!("[room] getRoomBaseInfo 批量状态接口失败: {error}");
                last_error = Some(error);
            }
        }

        let missing: Vec<u64> = uids
            .iter()
            .copied()
            .filter(|uid| !result.contains_key(uid))
            .collect();
        for uid in missing {
            let response = self
                .get_json(
                    "https://api.live.bilibili.com/room/v1/Room/getRoomInfoOld",
                    Some(BTreeMap::from([("mid".to_string(), uid.to_string())])),
                )
                .await;
            match response {
                Ok(response) if ensure_success(&response).is_ok() => {
                    if let Some(data) = response.get("data").filter(|data| !data.is_null()) {
                        let live_status = data
                            .get("liveStatus")
                            .or_else(|| data.get("live_status"))
                            .and_then(value_as_u64)
                            .unwrap_or(0);
                        result.insert(
                            uid,
                            LiveStatusInfo {
                                is_live: live_status == 1,
                                title: data
                                    .get("title")
                                    .and_then(Value::as_str)
                                    .unwrap_or_default()
                                    .to_string(),
                                live_start_time: None,
                            },
                        );
                    }
                }
                Ok(_) => {}
                Err(error) => last_error = Some(error),
            }
        }

        if result.is_empty() {
            return Err(last_error.unwrap_or_else(|| "备用开播状态接口均未返回结果".to_string()));
        }
        Ok(result)
    }

    /// 关注列表中正在直播的主播（添加主播子页的默认展示，需登录 Cookie）。
    /// 接口参考 PiliPlus：xlive/web-ucenter/user/following，仅保留 live_status == 1 的条目。
    pub async fn get_follow_lives(&self) -> Result<Vec<SearchRoomResult>, String> {
        let params = BTreeMap::from([
            ("page".to_string(), "1".to_string()),
            ("page_size".to_string(), "30".to_string()),
            ("ignoreRecord".to_string(), "1".to_string()),
            ("hit_ab".to_string(), "true".to_string()),
        ]);
        let response = self
            .get_json(
                "https://api.live.bilibili.com/xlive/web-ucenter/user/following",
                Some(params),
            )
            .await?;
        ensure_success(&response)?;

        let list = response
            .pointer("/data/list")
            .and_then(Value::as_array)
            .ok_or_else(|| "following 响应缺少 data.list".to_string())?;

        // following 接口一般不带 face：收集缺头像的 uid 合并成一次批量补取请求。
        // 逐个 uid 打 get_status_info_by_uids 会很快触发 HTTP 412 限频。
        let missing_uids: Vec<u64> = list
            .iter()
            .filter(|item| item.get("live_status").and_then(Value::as_u64) == Some(1))
            .filter(|item| media_url(item, &["face", "avatar", "uface"]).is_none())
            .filter_map(|item| item.get("uid").and_then(Value::as_u64))
            .collect();
        let mut avatars: std::collections::HashMap<u64, Option<String>> = self
            .fetch_users_info(&missing_uids)
            .await
            .into_iter()
            .map(|(uid, (_uname, avatar))| (uid, avatar))
            .collect();

        let mut result = Vec::new();
        for item in list {
            if item.get("live_status").and_then(Value::as_u64) != Some(1) {
                continue;
            }
            let Some(room_id) = item.get("roomid").and_then(Value::as_u64) else {
                continue;
            };
            let uid = item.get("uid").and_then(Value::as_u64);
            let avatar = media_url(item, &["face", "avatar", "uface"])
                .or_else(|| uid.and_then(|uid| avatars.remove(&uid)).flatten());
            result.push(SearchRoomResult {
                room_id,
                uid,
                uname: item
                    .get("uname")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                title: item
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                cover: media_url(
                    item,
                    &["room_cover", "cover", "cover_from_user", "user_cover"],
                ),
                avatar,
                is_live: true,
            });
        }

        Ok(result)
    }

    /// 视频信息（标题、UP 主、分 P 列表）。听视频模式用，无需 WBI 签名。
    pub async fn get_video_info(
        &self,
        bvid: &str,
    ) -> Result<crate::models::video::VideoInfo, String> {
        let response = self
            .get_json(
                "https://api.bilibili.com/x/web-interface/view",
                Some(BTreeMap::from([("bvid".to_string(), bvid.to_string())])),
            )
            .await?;
        ensure_success(&response)?;

        let data = response.get("data").cloned().unwrap_or_default();
        let pages = data
            .get("pages")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        // 合集/系列（ugc_season）：拍平全部 section 的 episodes 供联播
        let season = data.get("ugc_season").and_then(|s| {
            let title = s.get("title").and_then(Value::as_str)?.to_string();
            let id = s.get("id").and_then(Value::as_u64)?;
            let mut episodes = Vec::new();
            for section in s
                .get("sections")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
            {
                for ep in section
                    .get("episodes")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default()
                {
                    let Some(bvid) = ep.get("bvid").and_then(Value::as_str).map(String::from)
                    else {
                        continue;
                    };
                    let Some(cid) = ep.get("cid").and_then(Value::as_u64) else {
                        continue;
                    };
                    episodes.push(crate::models::video::SeasonEpisode {
                        bvid,
                        cid,
                        title: ep
                            .get("title")
                            .and_then(Value::as_str)
                            .or_else(|| ep.pointer("/arc/title").and_then(Value::as_str))
                            .unwrap_or_default()
                            .to_string(),
                        owner_name: ep
                            .pointer("/arc/owner/name")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                        cover: ep
                            .pointer("/arc/pic")
                            .and_then(Value::as_str)
                            .map(String::from),
                        duration: ep
                            .pointer("/arc/duration")
                            .and_then(Value::as_u64)
                            .unwrap_or(0),
                    });
                }
            }
            Some(crate::models::video::SeasonInfo {
                id,
                title,
                episodes,
            })
        });

        Ok(crate::models::video::VideoInfo {
            bvid: data
                .get("bvid")
                .and_then(Value::as_str)
                .unwrap_or(bvid)
                .to_string(),
            aid: data.get("aid").and_then(Value::as_u64).unwrap_or(0),
            title: data
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            owner_name: data
                .pointer("/owner/name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            owner_avatar: data
                .pointer("/owner/face")
                .and_then(Value::as_str)
                .map(String::from),
            cover: data.get("pic").and_then(Value::as_str).map(String::from),
            duration: data.get("duration").and_then(Value::as_u64).unwrap_or(0),
            pages: pages
                .iter()
                .filter_map(|p| {
                    Some(crate::models::video::VideoPage {
                        cid: p.get("cid").and_then(Value::as_u64)?,
                        page: p.get("page").and_then(Value::as_u64).unwrap_or(1) as u32,
                        part: p
                            .get("part")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                        duration: p.get("duration").and_then(Value::as_u64).unwrap_or(0),
                    })
                })
                .collect(),
            season,
        })
    }

    pub async fn send_video_danmaku(
        &self,
        bvid: &str,
        cid: u64,
        message: &str,
        progress: u64,
    ) -> Result<crate::models::video::VideoDanmaku, String> {
        let csrf = self
            .credential
            .as_ref()
            .and_then(|c| c.bili_jct.as_deref())
            .filter(|value| !value.is_empty())
            .ok_or("请先登录发送账号")?;
        let keys = self.get_or_fetch_wbi_keys().await?;
        let signed = sign_wbi(
            BTreeMap::from([
                ("csrf".into(), csrf.to_string()),
                ("web_location".into(), "1315873".into()),
            ]),
            &keys.mixin_key(),
        );
        let query = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(signed)
            .finish();
        let form = BTreeMap::from([
            ("type".into(), "1".into()),
            ("oid".into(), cid.to_string()),
            ("bvid".into(), bvid.to_string()),
            ("msg".into(), message.to_string()),
            ("progress".into(), progress.to_string()),
            ("mode".into(), "1".into()),
            ("color".into(), "16777215".into()),
            ("fontsize".into(), "25".into()),
            ("pool".into(), "0".into()),
            ("csrf".into(), csrf.to_string()),
            (
                "rnd".into(),
                chrono::Utc::now().timestamp_micros().to_string(),
            ),
        ]);
        let response = self
            .post_form(
                &format!("https://api.bilibili.com/x/v2/dm/post?{query}"),
                &form,
            )
            .await?;
        ensure_success(&response)?;
        let id = response
            .pointer("/data/dmid_str")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| response.pointer("/data/dmid").map(Value::to_string))
            .ok_or("发送响应缺少弹幕 ID")?;
        Ok(crate::models::video::VideoDanmaku {
            id,
            progress: progress as f64 / 1000.0,
            content: message.to_string(),
        })
    }

    /// 视频字幕（CC）：取第一条可用字幕轨的全文。无字幕返回空数组。
    pub async fn get_video_subtitle(
        &self,
        bvid: &str,
        cid: u64,
    ) -> Result<Vec<crate::models::video::SubtitleLine>, String> {
        let keys = self.get_or_fetch_wbi_keys().await?;
        let params = BTreeMap::from([
            ("bvid".to_string(), bvid.to_string()),
            ("cid".to_string(), cid.to_string()),
        ]);
        let signed = sign_wbi(params, &keys.mixin_key());
        let response = self
            .get_json("https://api.bilibili.com/x/player/wbi/v2", Some(signed))
            .await?;
        ensure_success(&response)?;

        let track = response
            .pointer("/data/subtitle/subtitles")
            .and_then(Value::as_array)
            .and_then(|list| list.first())
            .cloned();
        let Some(track) = track else {
            return Ok(Vec::new());
        };
        let subtitle_url = track
            .get("subtitle_url")
            .and_then(Value::as_str)
            .ok_or_else(|| "字幕轨缺少 subtitle_url".to_string())?;
        let subtitle_url = if subtitle_url.starts_with("//") {
            format!("https:{subtitle_url}")
        } else {
            subtitle_url.to_string()
        };

        let body = self.get_json(&subtitle_url, None).await?;
        let lines = body
            .get("body")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Ok(lines
            .iter()
            .filter_map(|line| {
                Some(crate::models::video::SubtitleLine {
                    from: line.get("from").and_then(Value::as_f64)?,
                    to: line.get("to").and_then(Value::as_f64).unwrap_or(0.0),
                    content: line
                        .get("content")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                })
            })
            .collect())
    }

    /// 视频评论（只读，type=1 视频评论）。sort：0 按时间，1 按点赞。
    pub async fn get_video_comments(
        &self,
        aid: u64,
        page: u32,
        sort: u32,
    ) -> Result<crate::models::video::CommentPage, String> {
        let response = self
            .get_json(
                "https://api.bilibili.com/x/v2/reply",
                Some(BTreeMap::from([
                    ("oid".to_string(), aid.to_string()),
                    ("type".to_string(), "1".to_string()),
                    ("sort".to_string(), sort.to_string()),
                    ("pn".to_string(), page.to_string()),
                    ("ps".to_string(), "20".to_string()),
                ])),
            )
            .await?;
        ensure_success(&response)?;

        let total = response
            .pointer("/data/cursor/all_count")
            .and_then(Value::as_i64)
            .or_else(|| {
                response
                    .pointer("/data/page/acount")
                    .and_then(Value::as_i64)
            })
            .unwrap_or(0);
        let replies = response
            .pointer("/data/replies")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        let list = replies
            .iter()
            .filter_map(|item| {
                Some(crate::models::video::VideoComment {
                    rpid: item.get("rpid").and_then(Value::as_u64)?,
                    member_name: item
                        .pointer("/member/uname")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    member_avatar: item
                        .pointer("/member/avatar")
                        .and_then(Value::as_str)
                        .map(String::from),
                    content: item
                        .pointer("/content/message")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    like: item.get("like").and_then(Value::as_u64).unwrap_or(0),
                    ctime: item.get("ctime").and_then(Value::as_i64).unwrap_or(0),
                    reply_count: item.get("rcount").and_then(Value::as_u64).unwrap_or(0),
                    action: item.get("action").and_then(Value::as_u64).unwrap_or(0),
                })
            })
            .collect();

        Ok(crate::models::video::CommentPage { total, list })
    }

    /// 搜索视频（听视频模式）。结果标题含高亮标签需剥除；时长为 mm:ss 字符串需换算秒。
    pub async fn search_videos(
        &self,
        keyword: &str,
        page: u32,
    ) -> Result<crate::models::video::SearchVideoPage, String> {
        let response = self
            .get_json(
                "https://api.bilibili.com/x/web-interface/search/type",
                Some(BTreeMap::from([
                    ("search_type".to_string(), "video".to_string()),
                    ("keyword".to_string(), keyword.to_string()),
                    ("page".to_string(), page.to_string()),
                    ("cover_type".to_string(), "user_cover".to_string()),
                ])),
            )
            .await?;
        ensure_success(&response)?;

        let data = response.get("data").cloned().unwrap_or_default();
        let total = data.get("numResults").and_then(Value::as_i64).unwrap_or(0);
        let results = data
            .get("result")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        let strip_html = |text: &str| -> String {
            let mut out = String::with_capacity(text.len());
            let mut in_tag = false;
            for ch in text.chars() {
                match ch {
                    '<' => in_tag = true,
                    '>' => in_tag = false,
                    c if !in_tag => out.push(c),
                    _ => {}
                }
            }
            out
        };

        let parse_duration = |text: &str| -> u64 {
            let parts: Vec<u64> = text
                .split(':')
                .filter_map(|p| p.trim().parse().ok())
                .collect();
            match parts.as_slice() {
                [s] => *s,
                [m, s] => m * 60 + s,
                [h, m, s] => h * 3600 + m * 60 + s,
                _ => 0,
            }
        };

        let list = results
            .iter()
            .filter_map(|item| {
                Some(crate::models::video::SearchVideoItem {
                    bvid: item.get("bvid").and_then(Value::as_str)?.to_string(),
                    title: item
                        .get("title")
                        .and_then(Value::as_str)
                        .map(|t| strip_html(t))
                        .unwrap_or_default(),
                    author: item
                        .get("author")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    cover: item.get("pic").and_then(Value::as_str).map(|u| {
                        if u.starts_with("//") {
                            format!("https:{u}")
                        } else {
                            u.to_string()
                        }
                    }),
                    duration: item
                        .get("duration")
                        .and_then(Value::as_str)
                        .map(parse_duration)
                        .unwrap_or(0),
                })
            })
            .collect();

        Ok(crate::models::video::SearchVideoPage {
            total,
            keyword: keyword.to_string(),
            list,
        })
    }

    /// 点赞/取消点赞评论（需登录）。like=true 点赞，false 取消。
    pub async fn like_reply(
        &self,
        oid: u64,
        rpid: u64,
        like: bool,
        csrf: &str,
    ) -> Result<(), String> {
        let form = BTreeMap::from([
            ("oid".to_string(), oid.to_string()),
            ("type".to_string(), "1".to_string()),
            ("rpid".to_string(), rpid.to_string()),
            (
                "action".to_string(),
                if like { "1" } else { "0" }.to_string(),
            ),
            ("csrf".to_string(), csrf.to_string()),
        ]);
        let response = self
            .post_form("https://api.bilibili.com/x/v2/reply/action", &form)
            .await?;
        ensure_success(&response)?;
        Ok(())
    }

    /// 发表评论（需登录）。root 非空时为回复子评论。
    pub async fn add_video_comment(
        &self,
        oid: u64,
        message: &str,
        root: Option<u64>,
        parent: Option<u64>,
        csrf: &str,
    ) -> Result<crate::models::video::VideoComment, String> {
        let mut form = BTreeMap::from([
            ("type".to_string(), "1".to_string()),
            ("oid".to_string(), oid.to_string()),
            ("message".to_string(), message.to_string()),
            ("csrf".to_string(), csrf.to_string()),
        ]);
        if let Some(root) = root {
            form.insert("root".to_string(), root.to_string());
            form.insert("parent".to_string(), parent.unwrap_or(root).to_string());
        }
        let response = self
            .post_form("https://api.bilibili.com/x/v2/reply/add", &form)
            .await?;
        ensure_success(&response)?;

        // 接口会回传创建的评论（data.reply），解析后供前端原位插入
        let reply = response
            .pointer("/data/reply")
            .cloned()
            .ok_or_else(|| "发评响应缺少 data.reply".to_string())?;
        Ok(crate::models::video::VideoComment {
            rpid: reply.get("rpid").and_then(Value::as_u64).unwrap_or(0),
            member_name: reply
                .pointer("/member/uname")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            member_avatar: reply
                .pointer("/member/avatar")
                .and_then(Value::as_str)
                .map(String::from),
            content: reply
                .pointer("/content/message")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            like: 0,
            ctime: reply.get("ctime").and_then(Value::as_i64).unwrap_or(0),
            reply_count: 0,
            action: 1,
        })
    }

    /// 评论的子评论（楼中楼，分页）
    pub async fn get_comment_replies(
        &self,
        oid: u64,
        root: u64,
        page: u32,
    ) -> Result<crate::models::video::CommentPage, String> {
        let response = self
            .get_json(
                "https://api.bilibili.com/x/v2/reply/reply",
                Some(BTreeMap::from([
                    ("oid".to_string(), oid.to_string()),
                    ("root".to_string(), root.to_string()),
                    ("type".to_string(), "1".to_string()),
                    ("pn".to_string(), page.to_string()),
                    ("ps".to_string(), "10".to_string()),
                    ("sort".to_string(), "1".to_string()),
                ])),
            )
            .await?;
        ensure_success(&response)?;

        let total = response
            .pointer("/data/page/count")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let replies = response
            .pointer("/data/replies")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        let list = replies
            .iter()
            .filter_map(|item| {
                Some(crate::models::video::VideoComment {
                    rpid: item.get("rpid").and_then(Value::as_u64)?,
                    member_name: item
                        .pointer("/member/uname")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    member_avatar: item
                        .pointer("/member/avatar")
                        .and_then(Value::as_str)
                        .map(String::from),
                    content: item
                        .pointer("/content/message")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    like: item.get("like").and_then(Value::as_u64).unwrap_or(0),
                    ctime: item.get("ctime").and_then(Value::as_i64).unwrap_or(0),
                    reply_count: 0,
                    action: item.get("action").and_then(Value::as_u64).unwrap_or(0),
                })
            })
            .collect();

        Ok(crate::models::video::CommentPage { total, list })
    }

    /// 稍后再看列表（只读取来听）
    pub async fn list_watch_later(
        &self,
    ) -> Result<Vec<crate::models::video::WatchLaterItem>, String> {
        let response = self
            .get_json("https://api.bilibili.com/x/v2/history/toview/web", None)
            .await?;
        ensure_success(&response)?;

        let list = response
            .pointer("/data/list")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        Ok(list
            .iter()
            .filter_map(|item| {
                Some(crate::models::video::WatchLaterItem {
                    aid: item.get("aid").and_then(Value::as_u64).unwrap_or(0),
                    bvid: item.get("bvid").and_then(Value::as_str)?.to_string(),
                    cid: item.get("cid").and_then(Value::as_u64).unwrap_or(0),
                    title: item
                        .get("title")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    owner_name: item
                        .pointer("/owner/name")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    owner_avatar: item
                        .pointer("/owner/face")
                        .and_then(Value::as_str)
                        .map(String::from),
                    cover: item.get("pic").and_then(Value::as_str).map(String::from),
                    duration: item.get("duration").and_then(Value::as_u64).unwrap_or(0),
                })
            })
            .collect())
    }

    /// 从稍后再看移除视频（需要登录与 csrf）。`aid` 为视频 avid。
    pub async fn remove_watch_later(&self, aid: u64) -> Result<(), String> {
        let csrf = self
            .credential
            .as_ref()
            .and_then(|credential| credential.bili_jct.as_deref())
            .filter(|value| !value.is_empty())
            .ok_or("请先登录")?;
        let form = BTreeMap::from([
            ("aid".to_string(), aid.to_string()),
            ("csrf".to_string(), csrf.to_string()),
        ]);
        let response = self
            .post_form("https://api.bilibili.com/x/v2/history/toview/del", &form)
            .await?;
        ensure_success(&response)
    }

    /// 视频音频流：DASH 音轨里取最高码率的 CDN 地址（需经本地代理补 Referer 取流）。
    /// playurl 需要 WBI 签名；fnval=16 即 DASH，音轨 id 越大码率越高（30280=192k）。
    pub async fn get_video_audio_url(
        &self,
        bvid: &str,
        cid: u64,
    ) -> Result<(String, String), String> {
        let keys = self.get_or_fetch_wbi_keys().await?;
        let params = BTreeMap::from([
            ("bvid".to_string(), bvid.to_string()),
            ("cid".to_string(), cid.to_string()),
            ("qn".to_string(), "80".to_string()),
            ("fnval".to_string(), "16".to_string()),
            ("fnver".to_string(), "0".to_string()),
            ("fourk".to_string(), "1".to_string()),
        ]);
        let signed = sign_wbi(params, &keys.mixin_key());

        let response = self
            .get_json(
                "https://api.bilibili.com/x/player/wbi/playurl",
                Some(signed),
            )
            .await?;
        ensure_success(&response)?;

        let audio = response
            .pointer("/data/dash/audio")
            .and_then(Value::as_array)
            .ok_or_else(|| "playurl 响应缺少 dash.audio（视频可能不支持 DASH）".to_string())?;
        if audio.is_empty() {
            return Err("dash.audio 为空".to_string());
        }

        // 选轨策略（借鉴 azusa-player）：按真实带宽降序，优先 mp4a 编码
        // （flac/dolby 音轨带宽更高但 WebView2 可能不支持解码），兜底取最高带宽轨
        let mut candidates: Vec<&Value> = audio.iter().collect();
        candidates.sort_by(|a, b| {
            let score = |v: &Value| {
                v.get("bandwidth")
                    .and_then(Value::as_u64)
                    .or_else(|| v.get("id").and_then(Value::as_u64))
                    .unwrap_or(0)
            };
            score(b).cmp(&score(a))
        });
        let best = candidates
            .iter()
            .find(|a| {
                a.get("codecs")
                    .and_then(Value::as_str)
                    .map(|c| c.contains("mp4a"))
                    .unwrap_or(true)
            })
            .unwrap_or(&candidates[0]);

        // URL 兜底链：base_url 失效时依次尝试 backup_url
        let url = ["base_url", "backup_url"]
            .iter()
            .find_map(|key| match best.get(key) {
                Some(Value::String(u)) => Some(u.clone()),
                Some(Value::Array(list)) => list.iter().find_map(|u| u.as_str().map(String::from)),
                _ => None,
            })
            .filter(|u| !u.is_empty())
            .ok_or_else(|| "音轨缺少可用 URL".to_string())?;
        let codec = best
            .get("codecs")
            .and_then(Value::as_str)
            .unwrap_or("mp4a.40.2")
            .to_string();
        Ok((url, codec))
    }

    /// 我创建的收藏夹列表（听视频模式的专辑入口，需登录）
    pub async fn list_fav_folders(
        &self,
        mid: u64,
    ) -> Result<Vec<crate::models::video::FavFolder>, String> {
        let response = self
            .get_json(
                "https://api.bilibili.com/x/v3/fav/folder/created/list-all",
                Some(BTreeMap::from([("up_mid".to_string(), mid.to_string())])),
            )
            .await?;
        ensure_success(&response)?;

        let list = response
            .pointer("/data/list")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        Ok(list
            .iter()
            .filter_map(|item| {
                Some(crate::models::video::FavFolder {
                    id: item.get("id").and_then(Value::as_u64)?,
                    title: item
                        .get("title")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    media_count: item.get("media_count").and_then(Value::as_u64).unwrap_or(0),
                })
            })
            .collect())
    }

    /// 收藏夹内视频（分页，type=2 仅视频稿件）
    pub async fn list_fav_resources(
        &self,
        media_id: u64,
        page: u32,
        size: u32,
    ) -> Result<crate::models::video::FavResourcePage, String> {
        let response = self
            .get_json(
                "https://api.bilibili.com/x/v3/fav/resource/list",
                Some(BTreeMap::from([
                    ("media_id".to_string(), media_id.to_string()),
                    ("pn".to_string(), page.to_string()),
                    ("ps".to_string(), size.to_string()),
                    ("keyword".to_string(), String::new()),
                    ("order".to_string(), "mtime".to_string()),
                    ("type".to_string(), "2".to_string()),
                    ("tid".to_string(), "0".to_string()),
                    ("platform".to_string(), "web".to_string()),
                ])),
            )
            .await?;
        ensure_success(&response)?;

        let total = response
            .pointer("/data/info/media_count")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let medias = response
            .pointer("/data/medias")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        let list = medias
            .iter()
            .filter_map(|item| {
                Some(crate::models::video::FavResource {
                    bvid: item.get("bvid").and_then(Value::as_str)?.to_string(),
                    title: item
                        .get("title")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    upper_name: item
                        .pointer("/upper/name")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    upper_avatar: item
                        .pointer("/upper/face")
                        .and_then(Value::as_str)
                        .map(String::from),
                    cover: item.get("cover").and_then(Value::as_str).map(String::from),
                    duration: item.get("duration").and_then(Value::as_u64).unwrap_or(0),
                })
            })
            .collect();

        Ok(crate::models::video::FavResourcePage { total, list })
    }

    pub async fn search_rooms_by_name(
        &self,
        keyword: &str,
        page: u32,
    ) -> Result<Vec<SearchRoomResult>, String> {
        let response = self
            .get_json(
                "https://api.bilibili.com/x/web-interface/search/type",
                Some(BTreeMap::from([
                    ("search_type".to_string(), "live".to_string()),
                    ("cover_type".to_string(), "user_cover".to_string()),
                    ("order".to_string(), "".to_string()),
                    ("keyword".to_string(), keyword.to_string()),
                    ("category_id".to_string(), "".to_string()),
                    ("__refresh__".to_string(), "".to_string()),
                    ("_extra".to_string(), "".to_string()),
                    ("highlight".to_string(), "0".to_string()),
                    ("single_column".to_string(), "0".to_string()),
                    ("page".to_string(), page.to_string()),
                ])),
            )
            .await?;

        ensure_success(&response)?;
        let result = response
            .get("data")
            .and_then(|data| data.get("result"))
            .cloned()
            .unwrap_or_default();

        // 解析正在直播的房间
        let live_items = result
            .get("live_room")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        let mut results: Vec<SearchRoomResult> = live_items
            .iter()
            .filter_map(|item| {
                let room_id = item.get("roomid").and_then(value_as_u64)?;
                let uname = item
                    .get("uname")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let title = item
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let cover = media_url(item, &["cover", "user_cover", "cover_from_user"]);

                Some(SearchRoomResult {
                    room_id,
                    uid: item.get("uid").and_then(value_as_u64),
                    uname: strip_em_tags(uname),
                    title: strip_em_tags(title),
                    cover,
                    avatar: media_url(item, &["uface", "face", "avatar"]),
                    is_live: item.get("live_status").and_then(Value::as_u64).unwrap_or(0) == 1,
                })
            })
            .collect();

        // 收集已有 room_id，避免重复
        let live_room_ids: std::collections::HashSet<u64> =
            results.iter().map(|r| r.room_id).collect();

        // 解析 live_user 结果（包含未直播的主播，带 roomid）
        let user_items = result
            .get("live_user")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        for item in user_items {
            let room_id = match item.get("roomid").and_then(value_as_u64) {
                Some(id) if id > 0 && !live_room_ids.contains(&id) => id,
                _ => continue,
            };

            let uname = item
                .get("uname")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let title = item
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let cover = media_url(&item, &["cover", "user_cover", "cover_from_user"]);

            results.push(SearchRoomResult {
                room_id,
                uid: item.get("uid").and_then(Value::as_u64),
                uname: strip_em_tags(uname),
                title: strip_em_tags(title),
                cover,
                avatar: media_url(&item, &["uface", "face", "avatar"]),
                is_live: item.get("live_status").and_then(Value::as_u64).unwrap_or(0) == 1,
            });
        }

        Ok(results)
    }

    pub async fn verify_login_status(&self) -> Result<LoginStatus, String> {
        let nav = self.nav().await?;

        Ok(LoginStatus {
            is_logged_in: nav.is_login,
            account: nav.mid.map(|mid| crate::models::account::Account {
                id: mid.to_string(),
                uid: mid,
                username: nav.uname.unwrap_or_else(|| "Bilibili 用户".to_string()),
                avatar: nav.face,
                expires_at: None,
            }),
        })
    }

    /// 通过 uid 获取主播名和头像。
    ///
    /// 主接口 `get_status_info_by_uids` 在某些网络/风控状态下会持续 412，
    /// 因此依次回退到主播信息接口与 web 名片接口，避免拿不到头像和昵称。
    async fn fetch_user_info(&self, uid: u64) -> (Option<String>, Option<String>) {
        let mut uname = None;
        let mut avatar = None;

        match self
            .get_json(
                "https://api.live.bilibili.com/room/v1/Room/get_status_info_by_uids",
                Some(BTreeMap::from([("uids[]".to_string(), uid.to_string())])),
            )
            .await
        {
            Ok(response) => {
                if let Some(entry) = response
                    .get("data")
                    .and_then(|data| data.get(uid.to_string()))
                {
                    let (name, face) = parse_author_entry(entry);
                    uname = name;
                    avatar = face;
                }
            }
            Err(error) => {
                log::debug!("[room] 补全主播信息主接口失败 uid={uid}，尝试备用接口: {error}");
            }
        }

        if uname.is_none() || avatar.is_none() {
            if let Some(master) = self.fetch_master_info(uid).await {
                if uname.is_none() {
                    uname = master.uname;
                }
                if avatar.is_none() {
                    avatar = master.avatar;
                }
            }
        }

        if uname.is_none() || avatar.is_none() {
            if let Some((name, face)) = self.fetch_web_card(uid).await {
                if uname.is_none() {
                    uname = name;
                }
                if avatar.is_none() {
                    avatar = face;
                }
            }
        }

        if uname.is_none() && avatar.is_none() {
            log::warn!("[room] 补全主播信息失败 uid={uid}: 主接口与备用接口均未返回有效信息");
        }

        (uname, avatar)
    }

    /// 主播信息接口（直播域）：返回昵称、头像与直播间号。
    async fn fetch_master_info(&self, uid: u64) -> Option<MasterInfo> {
        let response = self
            .get_json(
                "https://api.live.bilibili.com/live_user/v1/Master/info",
                Some(BTreeMap::from([("uid".to_string(), uid.to_string())])),
            )
            .await
            .ok()?;
        if ensure_success(&response).is_err() {
            return None;
        }
        let data = response.get("data")?;
        let info = data.get("info")?;
        let uname = info
            .get("uname")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(ToString::to_string);
        let avatar = media_url(info, &["face", "avatar"]);
        let room_id = data.get("room_id").and_then(value_as_u64);
        if uname.is_none() && avatar.is_none() && room_id.is_none() {
            return None;
        }
        Some(MasterInfo {
            uname,
            avatar,
            room_id,
        })
    }

    /// web 主站用户名片接口：返回昵称与头像（无需登录）。
    async fn fetch_web_card(&self, uid: u64) -> Option<(Option<String>, Option<String>)> {
        let response = self
            .get_json(
                "https://api.bilibili.com/x/web-interface/card",
                Some(BTreeMap::from([("mid".to_string(), uid.to_string())])),
            )
            .await
            .ok()?;
        if ensure_success(&response).is_err() {
            return None;
        }
        let card = response.pointer("/data/card")?;
        let uname = card
            .get("name")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(ToString::to_string);
        let avatar = media_url(card, &["face", "avatar"]);
        (uname.is_some() || avatar.is_some()).then_some((uname, avatar))
    }

    /// `xlive/web-room/v1/index/getRoomBaseInfo`：按 uid 批量查直播间基础信息。
    /// 支持重复 `uids=` 参数，一次可拉多个主播（含 live_status、标题、开播时间、昵称）。
    async fn fetch_room_base_infos(
        &self,
        uids: &[u64],
    ) -> Result<std::collections::HashMap<u64, Value>, String> {
        if uids.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        let query = uids
            .iter()
            .map(|uid| format!("uids={uid}"))
            .collect::<Vec<_>>()
            .join("&");
        let url = format!(
            "https://api.live.bilibili.com/xlive/web-room/v1/index/getRoomBaseInfo?{query}&req_biz=video"
        );
        let response = self.get_json(&url, None).await?;
        ensure_success(&response)?;
        let entries = response
            .pointer("/data/by_uids")
            .and_then(Value::as_object)
            .ok_or_else(|| "getRoomBaseInfo 响应缺少 data.by_uids".to_string())?;
        Ok(entries
            .iter()
            .filter_map(|(key, entry)| key.parse::<u64>().ok().map(|uid| (uid, entry.clone())))
            .collect())
    }

    /// 批量用户名片（需登录 Cookie）：`polymer/pc-electron/v1/user/cards`。
    /// 单次最多 50 个 uid，超限拆批。
    async fn fetch_user_cards(
        &self,
        uids: &[u64],
    ) -> Result<std::collections::HashMap<u64, (Option<String>, Option<String>)>, String> {
        if uids.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        if !self.effective_credential().has_sessdata() {
            return Err("未登录，跳过批量用户名片接口".to_string());
        }

        let mut result = std::collections::HashMap::new();
        for chunk in uids.chunks(50) {
            let joined = chunk
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(",");
            let response = self
                .get_json(
                    "https://api.bilibili.com/x/polymer/pc-electron/v1/user/cards",
                    Some(BTreeMap::from([("uids".to_string(), joined)])),
                )
                .await?;
            ensure_success(&response)?;
            let Some(data) = response.get("data").and_then(Value::as_object) else {
                continue;
            };
            for (mid, entry) in data {
                let Ok(uid) = mid.parse::<u64>() else {
                    continue;
                };
                let uname = entry
                    .get("name")
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
                    .map(ToString::to_string);
                let avatar = media_url(entry, &["face", "avatar"]);
                if uname.is_some() || avatar.is_some() {
                    result.insert(uid, (uname, avatar));
                }
            }
        }
        Ok(result)
    }

    /// 批量补取多个 uid 的主播名与头像：合并为一次 `get_status_info_by_uids` 请求。
    ///
    /// 关注列表等场景可能同时缺多个头像；逐个 uid 请求会迅速撞上该接口的限频
    /// （HTTP 412），反而让后续请求全部失败。主接口不可用时回退到
    /// `getRoomBaseInfo`（昵称）+ 批量用户名片 / `Master/info`（头像）。
    async fn fetch_users_info(
        &self,
        uids: &[u64],
    ) -> std::collections::HashMap<u64, (Option<String>, Option<String>)> {
        let mut result = std::collections::HashMap::new();
        if uids.is_empty() {
            return result;
        }

        let query = uids
            .iter()
            .map(|uid| format!("uids[]={uid}"))
            .collect::<Vec<_>>()
            .join("&");
        let url =
            format!("https://api.live.bilibili.com/room/v1/Room/get_status_info_by_uids?{query}");

        match self.get_json(&url, None).await {
            Ok(response) => {
                let data = response.get("data").and_then(Value::as_object);
                for uid in uids {
                    let Some(entry) = data.and_then(|data| data.get(&uid.to_string())) else {
                        continue;
                    };
                    let (uname, avatar) = parse_author_entry(entry);
                    if uname.is_some() || avatar.is_some() {
                        result.insert(*uid, (uname, avatar));
                    }
                }
            }
            Err(error) => {
                log::debug!(
                    "[room] 批量补全主播信息主接口失败（{} 个 uid），尝试备用接口: {error}",
                    uids.len()
                );
            }
        }

        let incomplete = |uid: u64,
                          result: &std::collections::HashMap<
            u64,
            (Option<String>, Option<String>),
        >| { !matches!(result.get(&uid), Some((Some(_), Some(_)))) };

        // 备用 1：getRoomBaseInfo 批量补昵称
        let missing: Vec<u64> = uids
            .iter()
            .copied()
            .filter(|uid| incomplete(*uid, &result))
            .collect();
        if !missing.is_empty() {
            if let Ok(entries) = self.fetch_room_base_infos(&missing).await {
                for uid in &missing {
                    let Some(entry) = entries.get(uid) else {
                        continue;
                    };
                    let Some(uname) = entry
                        .get("uname")
                        .and_then(Value::as_str)
                        .filter(|value| !value.is_empty())
                        .map(ToString::to_string)
                    else {
                        continue;
                    };
                    let slot = result.entry(*uid).or_insert((None, None));
                    if slot.0.is_none() {
                        slot.0 = Some(uname);
                    }
                }
            }
        }

        // 备用 2：批量用户名片补头像（登录账号可用）
        let need_avatar: Vec<u64> = uids
            .iter()
            .copied()
            .filter(|uid| !matches!(result.get(uid), Some((_, Some(_)))))
            .collect();
        if !need_avatar.is_empty() {
            if let Ok(cards) = self.fetch_user_cards(&need_avatar).await {
                for (uid, (uname, avatar)) in cards {
                    let slot = result.entry(uid).or_insert((None, None));
                    if slot.0.is_none() {
                        slot.0 = uname;
                    }
                    if slot.1.is_none() {
                        slot.1 = avatar;
                    }
                }
            }
        }

        // 备用 3：仍缺信息的逐个用 Master/info 兜底（命中限频后由闸门短路）
        let still_incomplete: Vec<u64> = uids
            .iter()
            .copied()
            .filter(|uid| incomplete(*uid, &result))
            .collect();
        for uid in still_incomplete {
            if let Some(master) = self.fetch_master_info(uid).await {
                let slot = result.entry(uid).or_insert((None, None));
                if slot.0.is_none() {
                    slot.0 = master.uname;
                }
                if slot.1.is_none() {
                    slot.1 = master.avatar;
                }
            }
        }

        result
    }

    pub async fn get_emoticons(&self, room_id: u64) -> Result<Vec<EmoticonPackage>, String> {
        let response = self
            .get_json(
                "https://api.live.bilibili.com/xlive/web-ucenter/v2/emoticon/GetEmoticons",
                Some(BTreeMap::from([
                    ("platform".to_string(), "pc".to_string()),
                    ("room_id".to_string(), room_id.to_string()),
                ])),
            )
            .await?;

        ensure_success(&response)?;

        let packages = response
            .get("data")
            .and_then(|data| data.get("data"))
            .and_then(Value::as_array)
            .ok_or_else(|| "表情列表缺少 data.data 字段".to_string())?;

        packages
            .iter()
            .map(parse_emoticon_package)
            .collect::<Result<Vec<_>, _>>()
    }

    /// 调用 v2 播放 API 获取直播流信息
    ///
    /// `only_audio=true` 时请求纯音频流（FLV 内仅含 AAC 音频轨）。
    /// 返回扁平化的 StreamInfo，内部导航 `stream[0].format[0].codec[0]`。
    pub async fn get_room_play_info(
        &self,
        room_id: u64,
        only_audio: bool,
    ) -> Result<StreamInfo, String> {
        let keys = self.get_or_fetch_wbi_keys().await?;

        // 请求参数与响应解析都放在 danmaku-kit：桌面与服务端共用同一份
        // `playurl_info` 导航路径，网页端后端接同样的 crate 即可。
        let params = crate::live::room_play_info_params(room_id, only_audio);
        let signed = sign_wbi(params, &keys.mixin_key());

        let response = self
            .get_json(
                "https://api.live.bilibili.com/xlive/web-room/v2/index/getRoomPlayInfo",
                Some(signed),
            )
            .await?;

        ensure_success(&response)?;

        let parsed = crate::live::parse_room_play_info(&response)?;
        Ok(StreamInfo {
            current_qn: parsed.current_qn,
            accept_qn: parsed.accept_qn,
            base_url: parsed.base_url,
            url_info: parsed
                .url_info
                .into_iter()
                .map(|info| UrlInfo {
                    host: info.host,
                    extra: info.extra,
                })
                .collect(),
            stream_url: parsed.stream_url,
            proxy_url: String::new(), // 由 IPC 命令填充
        })
    }

    /// 获取直播间关键帧快照（B 站每 5 分钟更新一次的静帧）。
    ///
    /// 与 [`Self::get_room_info_ex`] 命中同一个接口，但只保留抓帧回退需要的字段，
    /// 避免为了拿一张图再补取主播信息。
    pub async fn get_room_keyframe(
        &self,
        room_id: u64,
    ) -> Result<crate::live::RoomKeyframeInfo, String> {
        let response = self
            .get_json(
                "https://api.live.bilibili.com/room/v1/Room/get_info",
                Some(BTreeMap::from([(
                    "room_id".to_string(),
                    room_id.to_string(),
                )])),
            )
            .await?;

        ensure_success(&response)?;
        crate::live::parse_room_keyframe(&response)
    }

    /// 获取开播时间戳（Unix 秒），未开播返回 None
    pub async fn get_live_time(&self, room_id: u64) -> Result<Option<u64>, String> {
        let keys = self.get_or_fetch_wbi_keys().await?;

        let params = BTreeMap::from([
            ("room_id".to_string(), room_id.to_string()),
            ("protocol".to_string(), "0".to_string()),
            ("format".to_string(), "0".to_string()),
            ("codec".to_string(), "0,1".to_string()),
            ("qn".to_string(), "0".to_string()),
            ("platform".to_string(), "web".to_string()),
            ("ptype".to_string(), "8".to_string()),
            ("dolby".to_string(), "5".to_string()),
            ("panorama".to_string(), "1".to_string()),
        ]);

        let signed = sign_wbi(params, &keys.mixin_key());

        let response = self
            .get_json(
                "https://api.live.bilibili.com/xlive/web-room/v2/index/getRoomPlayInfo",
                Some(signed),
            )
            .await?;

        ensure_success(&response)?;

        let data = response
            .get("data")
            .ok_or_else(|| "getRoomPlayInfo 缺少 data 字段".to_string())?;

        let live_time = data.get("live_time").and_then(value_as_u64);
        let live_status = data.get("live_status").and_then(Value::as_u64).unwrap_or(0);

        // live_status: 1=直播中, 2=轮播中
        if live_status == 1 {
            Ok(live_time)
        } else {
            Ok(None)
        }
    }

    /// 点赞上报 API URL（未来可切换 WBI 认证）
    const LIKE_INFO_V3_REPORT_URL: &str =
        "https://api.live.bilibili.com/xlive/app-ucenter/v1/like_info_v3/like/likeReportV3";

    /// 进入直播间上报 API（web 端进入直播间时调用；观看时长/粉丝团亲密度等统计以此为准）
    const ROOM_ENTRY_ACTION_URL: &str =
        "https://api.live.bilibili.com/room/v1/Room/room_entry_action";

    /// 进入直播间上报（可选功能，设置 receive.entryAction 开启后由弹幕窗在进入直播间时调用）。
    /// 仅登录账号生效；失败由调用方决定是否提示，不阻塞进入流程。
    pub async fn room_entry_action(&self, room_id: u64) -> Result<BiliResponse, String> {
        let credential = self
            .credential
            .as_ref()
            .ok_or_else(|| "未登录，无法上报进入直播间".to_string())?;
        let csrf = credential
            .csrf()
            .ok_or_else(|| "Cookie 缺少 bili_jct".to_string())?;

        let form = BTreeMap::from([
            ("room_id".to_string(), room_id.to_string()),
            ("platform".to_string(), "pc".to_string()),
            ("csrf".to_string(), csrf.to_string()),
            ("csrf_token".to_string(), csrf.to_string()),
        ]);

        let response = self.post_form(Self::ROOM_ENTRY_ACTION_URL, &form).await?;

        let code = response.get("code").and_then(Value::as_i64).unwrap_or(-1) as i32;
        let message = response
            .get("message")
            .or_else(|| response.get("msg"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();

        if code == 0 {
            Ok(BiliResponse { code, message })
        } else {
            Err(if message.is_empty() {
                format!("进入直播间上报失败，错误码 {code}")
            } else {
                format!("{message}（错误码 {code}）")
            })
        }
    }

    /// 发送点赞
    ///
    /// 当前使用 csrf+cookie 认证，结构已预留 WBI 扩展。
    /// 未来切换 WBI 时只需替换 LIKE_INFO_V3_REPORT_URL 常量
    /// 并在 build_like_form 中调用 sign_wbi 即可。
    pub async fn send_like(
        &self,
        room_id: u64,
        anchor_id: u64,
        click_time: u32,
    ) -> Result<BiliResponse, String> {
        let credential = self
            .credential
            .as_ref()
            .ok_or_else(|| "未登录，无法点赞".to_string())?;

        credential.validate_for_send()?;
        let csrf = credential
            .csrf()
            .ok_or_else(|| "Cookie 缺少 bili_jct".to_string())?;

        // 严格解析 uid
        let uid_str = credential
            .dede_user_id
            .as_deref()
            .ok_or_else(|| "Cookie 缺少 DedeUserID".to_string())?;
        let uid: u64 = uid_str
            .parse()
            .map_err(|_| format!("DedeUserID 无效: {uid_str}"))?;

        let form = Self::build_like_form(room_id, anchor_id, click_time, csrf, uid);

        let response = self.post_form(Self::LIKE_INFO_V3_REPORT_URL, &form).await?;

        let code = response.get("code").and_then(Value::as_i64).unwrap_or(-1) as i32;
        let message = response
            .get("message")
            .or_else(|| response.get("msg"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();

        if code == 0 {
            Ok(BiliResponse { code, message })
        } else {
            Err(if message.is_empty() {
                format!("点赞失败，错误码 {code}")
            } else {
                format!("{message}（错误码 {code}）")
            })
        }
    }

    /// 构建点赞请求参数（当前 csrf 版，未来可升级为 WBI 签名）
    fn build_like_form(
        room_id: u64,
        anchor_id: u64,
        click_time: u32,
        csrf: &str,
        uid: u64,
    ) -> BTreeMap<String, String> {
        BTreeMap::from([
            ("room_id".to_string(), room_id.to_string()),
            ("anchor_id".to_string(), anchor_id.to_string()),
            ("click_time".to_string(), click_time.to_string()),
            ("uid".to_string(), uid.to_string()),
            ("web_location".to_string(), "444.8".to_string()),
            ("csrf".to_string(), csrf.to_string()),
            ("csrf_token".to_string(), csrf.to_string()),
        ])
    }

    /// 该接口是否处于限频退避窗口内；命中时直接短路，不发网络请求。
    fn check_rate_limit(&self, url: &str) -> Result<(), String> {
        let key = rate_limit_key(url);
        if let Some(remaining) = rate_limit_gate().remaining_secs(key) {
            return Err(format!("B站接口限频退避中（约还需 {remaining} 秒）: {key}"));
        }
        Ok(())
    }

    /// 记录一次限频命中（412/429 或业务码 -412），返回对外错误信息。
    fn note_rate_limited(&self, url: &str, reason: &str) -> String {
        let key = rate_limit_key(url);
        let backoff = rate_limit_gate().record_rate_limit(key);
        log::warn!("[bili] 接口限频（{reason}），退避 {backoff} 秒: {key}");
        format!("B站接口限频（{reason}），退避 {backoff} 秒: {key}")
    }

    async fn get_json(
        &self,
        url: &str,
        params: Option<BTreeMap<String, String>>,
    ) -> Result<Value, String> {
        self.check_rate_limit(url)?;

        let mut request = self.client.get(url).header("Referer", super::BILI_REFERER);

        // 始终发送 Cookie（至少包含 buvid3）
        let cookie_header = self.effective_credential().cookie_header();
        if !cookie_header.is_empty() {
            request = request.header("Cookie", cookie_header);
        }

        if let Some(params) = params {
            request = request.query(&params);
        }

        let response = request.send().await.map_err(|error| error.to_string())?;
        let status = response.status();
        if is_rate_limit_status(status) {
            let _ = response.text().await;
            return Err(self.note_rate_limited(url, &format!("HTTP {}", status.as_u16())));
        }
        let value = response
            .json::<Value>()
            .await
            .map_err(|error| format!("{error}（HTTP {}）", status.as_u16()))?;
        if value.get("code").and_then(Value::as_i64) == Some(-412) {
            return Err(self.note_rate_limited(url, "业务码 -412"));
        }
        rate_limit_gate().record_success(rate_limit_key(url));
        Ok(value)
    }

    async fn post_form(&self, url: &str, form: &BTreeMap<String, String>) -> Result<Value, String> {
        self.check_rate_limit(url)?;

        let mut request = self.client.post(url).header("Referer", super::BILI_REFERER);

        // 始终发送 Cookie（至少包含 buvid3）
        let cookie_header = self.effective_credential().cookie_header();
        if !cookie_header.is_empty() {
            request = request.header("Cookie", cookie_header);
        }

        let response = request
            .form(form)
            .send()
            .await
            .map_err(|error| error.to_string())?;
        let status = response.status();
        if is_rate_limit_status(status) {
            let _ = response.text().await;
            return Err(self.note_rate_limited(url, &format!("HTTP {}", status.as_u16())));
        }
        let value = response
            .json::<Value>()
            .await
            .map_err(|error| format!("{error}（HTTP {}）", status.as_u16()))?;
        if value.get("code").and_then(Value::as_i64) == Some(-412) {
            return Err(self.note_rate_limited(url, "业务码 -412"));
        }
        rate_limit_gate().record_success(rate_limit_key(url));
        Ok(value)
    }

    pub async fn send_danmaku(
        &self,
        room_id: u64,
        msg: &str,
        color: Option<u32>,
        mode: Option<u32>,
        dm_type: u32,
        emoticon_options: Option<String>,
    ) -> Result<BiliResponse, String> {
        let credential = self
            .credential
            .as_ref()
            .ok_or_else(|| "未登录，无法发送弹幕".to_string())?;

        credential.validate_for_send()?;
        let csrf = credential
            .csrf()
            .ok_or_else(|| "Cookie 缺少 bili_jct".to_string())?;
        let rnd = super::unix_secs().to_string();

        let mut form = BTreeMap::from([
            ("roomid".to_string(), room_id.to_string()),
            ("msg".to_string(), msg.to_string()),
            ("color".to_string(), color.unwrap_or(16_777_215).to_string()),
            ("fontsize".to_string(), "25".to_string()),
            ("mode".to_string(), mode.unwrap_or(1).to_string()),
            ("rnd".to_string(), rnd),
            ("bubble".to_string(), "0".to_string()),
            ("csrf".to_string(), csrf.to_string()),
            ("csrf_token".to_string(), csrf.to_string()),
            ("dm_type".to_string(), dm_type.to_string()),
        ]);

        if dm_type == 0 {
            form.insert("room_type".to_string(), "0".to_string());
        }

        if dm_type == 1 {
            form.insert(
                "data_extend".to_string(),
                serde_json::json!({"trackid": "-99998"}).to_string(),
            );
            form.insert(
                "emoticon_options".to_string(),
                emoticon_options.unwrap_or_else(|| "{}".to_string()),
            );
        }

        let response = self
            .post_form("https://api.live.bilibili.com/msg/send", &form)
            .await?;

        let code = response.get("code").and_then(Value::as_i64).unwrap_or(-1) as i32;
        let message = response
            .get("message")
            .or_else(|| response.get("msg"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();

        if code == 0 {
            Ok(BiliResponse { code, message })
        } else {
            Err(if message.is_empty() {
                format!("发送弹幕失败，错误码 {code}")
            } else {
                format!("{message}（错误码 {code}）")
            })
        }
    }

    /// 直播间礼物面板列表 URL（无需登录）
    const ROOM_GIFT_LIST_URL: &str =
        "https://api.live.bilibili.com/xlive/web-room/v1/giftPanel/roomGiftList";
    /// 礼物背包列表 URL（需登录，room_id 必须为真实房间号）
    const GIFT_BAG_LIST_URL: &str = "https://api.live.bilibili.com/xlive/web-room/v1/gift/bag_list";
    /// 直播间用户信息 URL（含瓜子余额 wallet 字段）
    const GIFT_WALLET_URL: &str =
        "https://api.live.bilibili.com/xlive/web-room/v1/index/getInfoByUser";
    /// 送礼端点（v2，对齐 web 直播间送礼函数）：背包 / 金瓜子 / 银瓜子
    const GIFT_SEND_BAG_URL: &str =
        "https://api.live.bilibili.com/xlive/revenue/v2/gift/sendBagMultiUser";
    const GIFT_SEND_GOLD_URL: &str =
        "https://api.live.bilibili.com/xlive/revenue/v2/gift/sendGoldMultiUser";
    const GIFT_SEND_SILVER_URL: &str =
        "https://api.live.bilibili.com/xlive/revenue/v2/gift/sendSilverMultiUser";

    /// 获取直播间礼物面板列表
    pub async fn get_room_gifts(&self, room_id: u64) -> Result<Vec<GiftConfig>, String> {
        // platform 必须是 pc（web 返回的 gift_config 为 null）
        let params = BTreeMap::from([
            ("platform".to_string(), "pc".to_string()),
            ("room_id".to_string(), room_id.to_string()),
        ]);
        let response = self
            .get_json(Self::ROOM_GIFT_LIST_URL, Some(params))
            .await?;
        ensure_success(&response)?;

        let list = response
            .pointer("/data/gift_config/base_config/list")
            .and_then(Value::as_array)
            .ok_or_else(|| "礼物列表接口缺少 data 字段".to_string())?;

        Ok(list
            .iter()
            .map(|item| GiftConfig {
                id: item.get("id").and_then(value_as_u64).unwrap_or(0),
                name: item
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                price: item.get("price").and_then(value_as_u64).unwrap_or(0),
                coin_type: item
                    .get("coin_type")
                    .and_then(Value::as_str)
                    .unwrap_or("gold")
                    .to_string(),
                desc: item
                    .get("desc")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                img_basic: item
                    .get("img_basic")
                    .and_then(Value::as_str)
                    .map(normalize_cover_url)
                    .unwrap_or_default(),
            })
            .collect())
    }

    /// 获取礼物背包列表（需登录；背包为空时接口返回 null，这里转为空数组）
    pub async fn get_gift_bag(&self, room_id: u64) -> Result<Vec<GiftBagItem>, String> {
        let credential = self
            .credential
            .as_ref()
            .ok_or_else(|| "未登录，无法读取礼物背包".to_string())?;
        credential.validate_for_send()?;

        let params = BTreeMap::from([
            ("t".to_string(), (super::unix_secs() * 1000).to_string()),
            ("room_id".to_string(), room_id.to_string()),
        ]);
        let response = self.get_json(Self::GIFT_BAG_LIST_URL, Some(params)).await?;
        ensure_success(&response)?;

        let list = response
            .pointer("/data/list")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        Ok(list
            .iter()
            .map(|item| GiftBagItem {
                bag_id: item.get("bag_id").and_then(value_as_u64).unwrap_or(0),
                gift_id: item.get("gift_id").and_then(value_as_u64).unwrap_or(0),
                gift_name: item
                    .get("gift_name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                gift_num: item.get("gift_num").and_then(value_as_u64).unwrap_or(0) as u32,
            })
            .collect())
    }

    /// 获取瓜子余额（金瓜子/银瓜子）
    pub async fn get_gift_wallet(&self, room_id: u64) -> Result<WalletInfo, String> {
        let params = BTreeMap::from([("room_id".to_string(), room_id.to_string())]);
        let response = self.get_json(Self::GIFT_WALLET_URL, Some(params)).await?;
        ensure_success(&response)?;

        let wallet = response
            .pointer("/data/wallet")
            .ok_or_else(|| "用户信息接口缺少 wallet 字段".to_string())?;

        Ok(WalletInfo {
            gold: wallet.get("gold").and_then(value_as_u64).unwrap_or(0),
            silver: wallet.get("silver").and_then(value_as_u64).unwrap_or(0),
        })
    }

    /// 发送礼物（打赏）
    ///
    /// 端点三选一（对齐 web 直播间送礼函数，v2 参数全部在 query 上）：
    /// - `bag_id > 0`：走背包库存，不扣费
    /// - `coin_type == "gold"`：真实扣金瓜子（1000 = 1 元）
    /// - 其余：银瓜子
    pub async fn send_gift(
        &self,
        room_id: u64,
        ruid: u64,
        gift_id: u64,
        gift_num: u32,
        bag_id: u64,
        coin_type: &str,
        price: u64,
    ) -> Result<BiliResponse, String> {
        if gift_num == 0 || gift_num > 1000 {
            return Err("gift_num 必须在 1~1000 之间".to_string());
        }
        if ruid == 0 {
            return Err("ruid 不能为 0".to_string());
        }

        let credential = self
            .credential
            .as_ref()
            .ok_or_else(|| "未登录，无法发送礼物".to_string())?;
        credential.validate_for_send()?;
        let csrf = credential
            .csrf()
            .ok_or_else(|| "Cookie 缺少 bili_jct".to_string())?;
        // 严格解析 uid
        let uid_str = credential
            .dede_user_id
            .as_deref()
            .ok_or_else(|| "Cookie 缺少 DedeUserID".to_string())?;
        let uid: u64 = uid_str
            .parse()
            .map_err(|_| format!("DedeUserID 无效: {uid_str}"))?;

        let url = if bag_id > 0 {
            Self::GIFT_SEND_BAG_URL
        } else if coin_type == "gold" {
            Self::GIFT_SEND_GOLD_URL
        } else {
            Self::GIFT_SEND_SILVER_URL
        };

        // v2 端点要求 receive_users 为 JSON 数组、statistics 为紧凑 JSON
        let live_statistics = serde_json::json!({
            "pc_client": "pc_web",
            "jumpfrom": "-99998",
            "room_category": "-99998",
            "source_event": 0,
            "official_channel": {
                "program_room_id": "-99998",
                "program_up_id": "-99998"
            }
        })
        .to_string();
        let statistics = serde_json::json!({
            "platform": 5,
            "pc_client": "pc_web",
            "appId": 100
        })
        .to_string();
        let receive_users = format!("[{{\"uid\":{ruid}}}]");

        let params = BTreeMap::from([
            ("uid".to_string(), uid.to_string()),
            ("gift_id".to_string(), gift_id.to_string()),
            ("ruid".to_string(), ruid.to_string()),
            ("send_ruid".to_string(), "0".to_string()),
            ("gift_num".to_string(), gift_num.to_string()),
            ("coin_type".to_string(), coin_type.to_string()),
            ("bag_id".to_string(), bag_id.to_string()),
            ("platform".to_string(), "pc".to_string()),
            ("biz_code".to_string(), "Live".to_string()),
            ("biz_id".to_string(), room_id.to_string()),
            ("storm_beat_id".to_string(), "0".to_string()),
            ("metadata".to_string(), String::new()),
            ("price".to_string(), price.to_string()),
            ("receive_users".to_string(), receive_users),
            ("all_flag".to_string(), "1".to_string()),
            ("live_statistics".to_string(), live_statistics),
            ("statistics".to_string(), statistics),
            ("web_location".to_string(), "444.8".to_string()),
            ("csrf_token".to_string(), csrf.to_string()),
            ("csrf".to_string(), csrf.to_string()),
            ("visit_id".to_string(), String::new()),
        ]);

        let referer = format!("https://live.bilibili.com/{room_id}");
        let response = self
            .post_query(url, &params, &referer, "https://live.bilibili.com")
            .await?;

        let code = response.get("code").and_then(Value::as_i64).unwrap_or(-1) as i32;
        let message = response
            .get("message")
            .or_else(|| response.get("msg"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();

        if code == 0 {
            Ok(BiliResponse { code, message })
        } else if code == -101 {
            Err("登录已过期，请重新登录后再送礼".to_string())
        } else {
            Err(if message.is_empty() {
                format!("发送礼物失败，错误码 {code}")
            } else {
                format!("{message}（错误码 {code}）")
            })
        }
    }

    /// 以 query 参数发送 POST（v2 送礼端点：参数在 query 上、无 body）。
    ///
    /// 相比 post_form 额外指定 live 域 referer/origin；响应非 JSON
    /// （HTML 风控页）时返回友好错误。
    async fn post_query(
        &self,
        url: &str,
        params: &BTreeMap<String, String>,
        referer: &str,
        origin: &str,
    ) -> Result<Value, String> {
        self.check_rate_limit(url)?;

        let mut request = self
            .client
            .post(url)
            .header("Referer", referer)
            .header("Origin", origin)
            .header("Content-Type", "application/x-www-form-urlencoded");

        // 始终发送 Cookie（至少包含 buvid3）
        let cookie_header = self.effective_credential().cookie_header();
        if !cookie_header.is_empty() {
            request = request.header("Cookie", cookie_header);
        }

        let response = request
            .query(params)
            .send()
            .await
            .map_err(|error| error.to_string())?;
        let status = response.status();
        if is_rate_limit_status(status) {
            let _ = response.text().await;
            return Err(self.note_rate_limited(url, &format!("HTTP {}", status.as_u16())));
        }

        let text = response.text().await.map_err(|error| error.to_string())?;
        let value: Value = serde_json::from_str(&text)
            .map_err(|_| "送礼请求被拦截，响应异常（可能触发风控，请稍后重试）".to_string())?;
        if value.get("code").and_then(Value::as_i64) == Some(-412) {
            return Err(self.note_rate_limited(url, "业务码 -412"));
        }
        rate_limit_gate().record_success(rate_limit_key(url));
        Ok(value)
    }
}

#[derive(Debug, Clone)]
pub struct NavInfo {
    pub is_login: bool,
    pub mid: Option<u64>,
    pub uname: Option<String>,
    pub face: Option<String>,
    pub wbi_keys: WbiKeys,
}

fn ensure_success(response: &Value) -> Result<(), String> {
    let code = response.get("code").and_then(Value::as_i64).unwrap_or(-1);
    if code == 0 {
        Ok(())
    } else {
        Err(response
            .get("message")
            .or_else(|| response.get("msg"))
            .and_then(Value::as_str)
            .unwrap_or("Bilibili API 请求失败")
            .to_string())
    }
}

fn get_str<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("缺少字段: {key}"))
}

fn value_as_u64(value: &Value) -> Option<u64> {
    value
        .as_u64()
        .or_else(|| value.as_i64().and_then(|number| u64::try_from(number).ok()))
}

/// 解析 `x/web-interface/nav` 响应（调用方已判断业务码）。
///
/// 匿名访问时响应外层 `code = -101`，但 `data.isLogin = false` 且
/// `data.wbi_img` 有效；这里只读取 data，不要求已登录。
fn parse_nav_response(response: &Value) -> Result<NavInfo, String> {
    let data = response
        .get("data")
        .ok_or_else(|| "nav 接口缺少 data 字段".to_string())?;

    let wbi_img = data
        .get("wbi_img")
        .ok_or_else(|| "nav 接口缺少 wbi_img 字段".to_string())?;

    let img_url = get_str(wbi_img, "img_url")?;
    let sub_url = get_str(wbi_img, "sub_url")?;
    let keys = WbiKeys {
        img_key: extract_wbi_key_from_url(img_url).ok_or_else(|| "无法解析 img_key".to_string())?,
        sub_key: extract_wbi_key_from_url(sub_url).ok_or_else(|| "无法解析 sub_key".to_string())?,
    };

    Ok(NavInfo {
        is_login: data
            .get("isLogin")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        mid: data.get("mid").and_then(value_as_u64).or_else(|| {
            data.get("mid")
                .and_then(Value::as_str)
                .and_then(|v| v.parse().ok())
        }),
        uname: data
            .get("uname")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        face: data
            .get("face")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        wbi_keys: keys,
    })
}

fn strip_em_tags(input: &str) -> String {
    Regex::new(r"</?em[^>]*>")
        .map(|regex| regex.replace_all(input, "").to_string())
        .unwrap_or_else(|_| input.to_string())
}

fn normalize_cover_url(input: &str) -> String {
    let url = strip_em_tags(input);
    if url.starts_with("http://") || url.starts_with("https://") {
        url
    } else if url.starts_with("//") {
        format!("https:{url}")
    } else {
        format!("https://{url}")
    }
}

/// 从 JSON 对象按候选键顺序取第一个可用的图片外链并归一化。
///
/// 空串、非字符串与不安全的协议都会被跳过；B 站不同接口对封面/头像的键名
/// 不统一（`user_cover` / `cover_from_user` / `face` / `uface`），统一在这里收口。
fn media_url(object: &Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        object
            .get(*key)
            .and_then(Value::as_str)
            .and_then(|raw| crate::util::normalize_media_url(&strip_em_tags(raw)))
    })
}

/// 从 `get_status_info_by_uids` 的单条结果提取主播名与头像。
///
/// 限频降级时接口可能返回空串（code=0 但 uname/face 为空）：归一为 None，
/// 避免空串参与 upsert 覆盖库里的有效值。
fn parse_author_entry(entry: &Value) -> (Option<String>, Option<String>) {
    let uname = entry
        .get("uname")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string);
    let avatar = media_url(entry, &["face", "avatar"]);
    (uname, avatar)
}

/// `live_user/v1/Master/info` 的解析结果。
struct MasterInfo {
    uname: Option<String>,
    avatar: Option<String>,
    room_id: Option<u64>,
}

/// 解析开播时间：兼容秒级时间戳与 B 站返回的北京时间字符串（`YYYY-MM-DD HH:MM:SS`）。
fn parse_live_start_time(entry: &Value) -> Option<i64> {
    use chrono::TimeZone;

    let value = entry.get("live_time")?;
    if let Some(timestamp) = value.as_i64() {
        return (timestamp > 0).then_some(timestamp);
    }
    let text = value.as_str()?.trim();
    if text.is_empty() || text.starts_with("0000") {
        return None;
    }
    let naive = chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S").ok()?;
    let offset = chrono::FixedOffset::east_opt(8 * 3600)?;
    offset
        .from_local_datetime(&naive)
        .single()
        .map(|time| time.timestamp())
}

fn parse_emoticon_package(value: &Value) -> Result<EmoticonPackage, String> {
    Ok(EmoticonPackage {
        pkg_id: value
            .get("pkg_id")
            .and_then(value_as_u64)
            .unwrap_or_default(),
        pkg_name: value
            .get("pkg_name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        pkg_type: value.get("pkg_type").and_then(value_as_u64),
        current_cover: value
            .get("current_cover")
            .and_then(Value::as_str)
            .map(normalize_cover_url),
        emoticons: value
            .get("emoticons")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .map(parse_emoticon)
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?
            .unwrap_or_default(),
    })
}

fn parse_emoticon(value: &Value) -> Result<Emoticon, String> {
    let url = value
        .get("url")
        .and_then(Value::as_str)
        .ok_or_else(|| "表情缺少 url 字段".to_string())?;

    Ok(Emoticon {
        emoji: value
            .get("emoji")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        descript: value
            .get("descript")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        url: normalize_cover_url(url),
        perm: value.get("perm").and_then(value_as_u64),
        emoticon_unique: value
            .get("emoticon_unique")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        emoticon_id: value.get("emoticon_id").and_then(value_as_u64),
        pkg_id: value.get("pkg_id").and_then(value_as_u64),
        height: value.get("height").and_then(value_as_u64),
        width: value.get("width").and_then(value_as_u64),
        is_dynamic: value.get("is_dynamic").and_then(value_as_u64),
        unlock_show_text: value
            .get("unlock_show_text")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        emoticon_options: value.get("emoticon_options").cloned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// 直播间封面：优先用户封面，`cover_from_user`、`keyframe` 依次兜底；
    /// 缺字段或空串返回 None，不产出空地址。
    #[test]
    fn picks_room_cover_with_fallbacks() {
        let with_user_cover = json!({
            "user_cover": "https://i0.hdslb.com/bfs/live/a.jpg",
            "keyframe": "https://i0.hdslb.com/bfs/live-key-frame/b.jpg"
        });
        assert_eq!(
            media_url(
                &with_user_cover,
                &["user_cover", "cover", "cover_from_user", "keyframe"]
            ),
            Some("https://i0.hdslb.com/bfs/live/a.jpg".to_string())
        );

        let fallback = json!({
            "user_cover": "",
            "cover_from_user": "https://i0.hdslb.com/bfs/live/b.jpg"
        });
        assert_eq!(
            media_url(
                &fallback,
                &["user_cover", "cover", "cover_from_user", "keyframe"]
            ),
            Some("https://i0.hdslb.com/bfs/live/b.jpg".to_string())
        );

        let keyframe_only = json!({ "keyframe": "https://i0.hdslb.com/bfs/live-key-frame/c.jpg" });
        assert_eq!(
            media_url(
                &keyframe_only,
                &["user_cover", "cover", "cover_from_user", "keyframe"]
            ),
            Some("https://i0.hdslb.com/bfs/live-key-frame/c.jpg".to_string())
        );

        assert_eq!(
            media_url(&json!({ "user_cover": null }), &["user_cover", "cover"]),
            None
        );
    }

    /// 头像字段在房间接口里叫 face，在搜索接口里叫 uface，都要统一到 https。
    #[test]
    fn picks_avatar_and_normalizes_protocol_relative_url() {
        let entry = json!({ "face": "//i1.hdslb.com/bfs/face/a.jpg" });
        assert_eq!(
            media_url(&entry, &["face", "avatar"]),
            Some("https://i1.hdslb.com/bfs/face/a.jpg".to_string())
        );
        let search_entry = json!({ "uface": "http://i2.hdslb.com/bfs/face/b.jpg" });
        assert_eq!(
            media_url(&search_entry, &["uface", "face", "avatar"]),
            Some("https://i2.hdslb.com/bfs/face/b.jpg".to_string())
        );
        assert_eq!(media_url(&json!({}), &["face", "avatar"]), None);
    }

    /// 限频退避按连续命中次数指数增长，成功后清零；query 不影响退避键。
    #[test]
    fn rate_limit_gate_backs_off_exponentially_and_resets() {
        let gate = RateLimitGate::new();
        let key = "/status";
        assert_eq!(gate.remaining_secs_at(key, 1_000), None);
        assert_eq!(gate.record_rate_limit_at(key, 1_000), 120);
        assert_eq!(gate.remaining_secs_at(key, 1_000), Some(120));
        // 退避窗口内的并发 412 不叠加计数，沿用当前窗口
        assert_eq!(gate.record_rate_limit_at(key, 1_010), 110);
        assert_eq!(gate.record_rate_limit_at(key, 1_120), 240);
        assert_eq!(gate.remaining_secs_at(key, 1_120), Some(240));
        assert_eq!(gate.record_rate_limit_at(key, 1_360), 480);
        assert_eq!(gate.record_rate_limit_at(key, 1_840), 900);
        assert_eq!(gate.record_rate_limit_at(key, 2_740), 900);

        gate.record_success(key);
        assert_eq!(gate.remaining_secs_at(key, 2_740), None);
        assert_eq!(gate.record_rate_limit_at(key, 2_740), 120);

        assert_eq!(
            rate_limit_key(
                "https://api.live.bilibili.com/room/v1/Room/get_status_info_by_uids?uids[]=1"
            ),
            "https://api.live.bilibili.com/room/v1/Room/get_status_info_by_uids"
        );
    }

    /// 收到 HTTP 412 后记录退避；退避窗口内的同一接口请求不再触网。
    #[tokio::test]
    async fn get_json_backs_off_http_412_without_touching_network_again() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let hits = Arc::new(AtomicUsize::new(0));
        let hits_server = hits.clone();
        let server = tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                hits_server.fetch_add(1, Ordering::SeqCst);
                let mut buffer = [0u8; 2048];
                let _ = socket.read(&mut buffer).await;
                let _ = socket
                    .write_all(
                        b"HTTP/1.1 412 Precondition Failed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                    )
                    .await;
            }
        });

        let client = BiliApiClient::new(
            reqwest::Client::builder().no_proxy().build().unwrap(),
            None,
            Arc::new(Mutex::new(WbiKeyCache::default())),
        );
        let url = format!("http://{addr}/room/v1/Room/get_status_info_by_uids?uids%5B%5D=1");

        let first = client.get_json(&url, None).await.unwrap_err();
        assert!(first.contains("412"), "unexpected error: {first}");
        assert!(rate_limit_gate()
            .remaining_secs(rate_limit_key(&url))
            .is_some());

        let second = client.get_json(&url, None).await.unwrap_err();
        assert!(second.contains("退避中"), "unexpected error: {second}");
        assert_eq!(hits.load(Ordering::SeqCst), 1);

        rate_limit_gate().record_success(rate_limit_key(&url));
        server.abort();
    }

    /// HTTP 200 但业务码 -412 同样按限频处理。
    #[tokio::test]
    async fn get_json_backs_off_business_code_minus_412() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                let mut buffer = [0u8; 2048];
                let _ = socket.read(&mut buffer).await;
                let body = r#"{"code":-412,"message":"request was banned","ttl":1}"#;
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(response.as_bytes()).await;
            }
        });

        let client = BiliApiClient::new(
            reqwest::Client::builder().no_proxy().build().unwrap(),
            None,
            Arc::new(Mutex::new(WbiKeyCache::default())),
        );
        let url = format!("http://{addr}/banned/endpoint");

        let error = client.get_json(&url, None).await.unwrap_err();
        assert!(error.contains("-412"), "unexpected error: {error}");
        assert!(rate_limit_gate()
            .remaining_secs(rate_limit_key(&url))
            .is_some());

        rate_limit_gate().record_success(rate_limit_key(&url));
        server.abort();
    }

    /// 开播时间兼容秒级时间戳与北京时间字符串；未开播的占位值归一为 None。
    #[test]
    fn parses_live_start_time_from_timestamp_and_beijing_string() {
        assert_eq!(
            parse_live_start_time(&json!({ "live_time": 1798171399 })),
            Some(1798171399)
        );
        assert_eq!(
            parse_live_start_time(&json!({ "live_time": "2026-12-25 19:27:17" })),
            Some(1798198037)
        );
        assert_eq!(parse_live_start_time(&json!({ "live_time": 0 })), None);
        assert_eq!(
            parse_live_start_time(&json!({ "live_time": "0000-00-00 00:00:00" })),
            None
        );
        assert_eq!(parse_live_start_time(&json!({})), None);
    }

    /// 匿名访问 nav 返回 code=-101（账号未登录），但 data 里仍有有效 wbi_img；
    /// 必须能解析出 WBI 密钥，否则匿名场景拿不到密钥、getDanmuInfo 全部失败。
    #[test]
    fn parses_nav_response_when_anonymous_returns_minus_101() {
        let response = json!({
            "code": -101,
            "message": "账号未登录",
            "ttl": 1,
            "data": {
                "isLogin": false,
                "wbi_img": {
                    "img_url": "https://i0.hdslb.com/bfs/wbi/7cd084941338484aae1ad9425b84077c.png",
                    "sub_url": "https://i0.hdslb.com/bfs/wbi/4932caff0ff746eab6f01bf08b70ac45.png"
                }
            }
        });
        let nav = parse_nav_response(&response).unwrap();
        assert!(!nav.is_login);
        assert_eq!(nav.wbi_keys.img_key, "7cd084941338484aae1ad9425b84077c");
        assert_eq!(nav.wbi_keys.sub_key, "4932caff0ff746eab6f01bf08b70ac45");
        assert_eq!(nav.wbi_keys.mixin_key().len(), 32);
    }
}
