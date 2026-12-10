# 契约校准表

对照上游 LAPLACE Chat SDK 的标准化事件（见 [`reference/laplace-event-types.md`](./reference/laplace-event-types.md)），校准 `danmaku-kit` 自己的 `DanmakuEvent` 契约。

机器可读版本：`crates/danmaku-kit/data/laplace-events.json`（`npm run dictionary` 生成）。

## 覆盖状态

上游 39 个事件中，**33 个已移植**，6 个是不参与解析的内部容器类型（`OnlineRankV3*`、`UInfoAnon`）。`cargo test` 里的 `upstream_event_coverage_is_complete` 会在出现新的未移植事件时失败。

| LAPLACE 事件 | 原始 cmd | danmaku-kit `type` |
| --- | --- | --- |
| `Message` | `DANMU_MSG`、`DANMU_MSG_MIRROR`、`LIVE_OPEN_PLATFORM_DM` | `danmaku` |
| `Gift` | `SEND_GIFT`、`SEND_GIFT_V2`、`LIVE_OPEN_PLATFORM_SEND_GIFT` | `gift` |
| `Interaction` | `INTERACT_WORD`、`INTERACT_WORD_V2`、`LIVE_OPEN_PLATFORM_LIVE_ROOM_ENTER` | `entry` |
| `Toast` | `USER_TOAST_MSG`、`USER_TOAST_MSG_V2`、`LIVE_OPEN_PLATFORM_GUARD` | `guard` |
| `LikeClick` | `LIKE_INFO_V3_CLICK`、`LIVE_OPEN_PLATFORM_LIKE` | `like` |
| `LiveStart` | `LIVE`、`LIVE_OPEN_PLATFORM_LIVE_START` | `live` |
| `LiveEnd` | `PREPARING`、`LIVE_OPEN_PLATFORM_LIVE_END` | `preparing` |
| `SuperChat` | `SUPER_CHAT_MESSAGE`、`_JPN`、`LIVE_OPEN_PLATFORM_SUPER_CHAT` | `superChat` |
| `SuperChatDelete` | `SUPER_CHAT_MESSAGE_DELETE` | `superChatDelete` |
| `RecallDanmaku` | `RECALL_DANMU_MSG` | `recall` |
| `LikesUpdate` | `LIKE_INFO_V3_UPDATE` | `likes` |
| `OnlineUpdate` | `ONLINE_RANK_COUNT` | `online` |
| `OnlineRankUpdate` | `ONLINE_RANK_V2`、`ONLINE_RANK_V3` | `onlineRank` |
| `WatchedUpdate` | `WATCHED_CHANGE` | `watched` |
| `RoomMetaUpdate` | `ROOM_REAL_TIME_MESSAGE_UPDATE` | `roomMeta` |
| `RoomNameUpdate` | `ROOM_CHANGE` | `roomName` |
| `RoomMuteOn` / `RoomMuteOff` | `ROOM_SILENT_ON` / `ROOM_SILENT_OFF` | `roomMuteOn` / `roomMuteOff` |
| `UserBlock` | `ROOM_BLOCK_MSG` | `userBlock` |
| `LiveWarning` / `LiveCutoff` | `WARNING` / `CUT_OFF` | `liveWarning` / `liveCutoff` |
| `System` | `SYSTEM_MSG` | `system` |
| `Notice` | `COMMON_NOTICE_DANMAKU` | `notice` |
| `EntryEffect` | `ENTRY_EFFECT` | `entryEffect` |
| `EffectMessage` | `EFFECT_DANMAKU_MSG` | `effectMessage` |
| `Mvp` | `USER_VIRTUAL_MVP` | `mvp` |
| `ModAssign` / `ModRevoke` / `ModList` | `room_admin_entrance` / `ROOM_ADMIN_REVOKE` / `ROOM_ADMINS` | `modAssign` / `modRevoke` / `modList` |
| `LotteryStart` / `LotteryResult` | `ANCHOR_LOT_START` / `ANCHOR_LOT_AWARD` | `lotteryStart` / `lotteryResult` |
| `RedEnvelopeStart` | `POPULARITY_RED_POCKET_START`、`_V2_START` | `redEnvelopeStart` |
| `RedEnvelopeResult` | `POPULARITY_RED_POCKET_WINNER_LIST`、`_V2_WINNER_LIST` | `redEnvelopeResult` |

## 刻意保留的差异

### 事件名

`type` 取值不复刻上游（`message` / `superchat` / `live-start` 等）。这些取值已被 DeskRadio 前端、`@danmaku-kit/ui` 和既有数据库记录使用，改名属于破坏性变更。

### 时间

上游同时给原始单位和 `timestampNormalized`（毫秒）；本仓库只有 `timestamp`，统一为 Unix **秒**。`to_unix_seconds` 会识别秒 / 毫秒 / 微秒 / 纳秒四档：

| 数量级 | 判定 | 例子 |
| --- | --- | --- |
| ≥ 1e17 | 纳秒 | `ENTRY_EFFECT.trigger_time`、`INTERACT_WORD.trigger_time` |
| ≥ 1e14 | 微秒 | 少见 |
| ≥ 1e11 | 毫秒 | `DANMU_MSG.info[0][4]` |
| 其余 | 秒 | 礼物、SC、舰长的 `timestamp` |

### 金额

上游 `price` 是含折扣与数量的总价，另有 `priceNormalized`；本仓库 `price` 是**单价**，数量放 `count`，由 UI 按 `单价 × 数量 ÷ 1000` 换算。红包与 MVP 这类无法用单价表达的，额外提供 `priceNormalized`（元）。

### 事件专属字段

上游把字段平铺在事件对象上；本仓库统一放进 `DanmakuEvent.extra`（`EventExtra`），再通过 `#[serde(flatten)]` 平铺到同一层 JSON。这样：

- 未使用的字段不输出，既有消息序列化结果不变；
- 新增事件类型不需要给 30 个字段都写 `None`。

### 其他

| 字段 | LAPLACE | 本仓库 | 原因 |
| --- | --- | --- | --- |
| 房间 | `origin` / `originIdx` | `room_id` | 单连接单房间，无索引概念 |
| 昵称 / 正文 | `username` / `message` | `username` / `content` | 与既有 UI props 一致 |
| 颜色 | `nameColor`（`#RRGGBB` 字符串） | `color`（u32）+ `extra.nameColor` | 原始值是整数，另存解析后的字符串 |
| 勋章 | `medal: FansMedal`（完整对象） | `medal: Option<Medal>`（名称/等级/点亮） | UI 只用这三项 |
| 已读状态 | `read: boolean` | 无 | 会话状态不属于事件 |
| 主播判定 | `userType: 100` | `extra.userType` 只给 0/1 | 判定主播需要外部传入主播 uid |

## 工具函数

`src/util.rs` 移植了上游 `utils/`，数值语义逐位一致：

| 函数 | 说明 |
| --- | --- |
| `generate_anon_uid` / `is_anon_uid` / `get_anon_info` / `resolve_uid` | 匿名房间 uid 派生（cyrb53，**哈希不可更改**，已参与历史数据去重） |
| `enforce_https` | 头像等 URL 提升到 HTTPS |
| `duration_by_price` | 按金额推导特效时长（13 档） |
| `guard_info` | 大航海等级 → 名称与表价 |
| `perk_level_from_guard_icon` | 千舰图标识别 |
| `generate_laplace_uid` | 开放平台 `open_id` → 数字 uid |

## 怎么用

1. 写新解析器前，在 `reference/laplace-event-types.md` 里搜对应 `Interface`，照抄字段语义与单位。
2. 需要看原始 payload 结构时，查 `reference/bilibili-internal.d.ts` 的 `WebSocket.Prod.<CMD>`。
3. 实现后更新本表与 `scripts/build-event-dictionary.mjs` 的 `danmakuKitMapping`，跑 `npm run dictionary`。
4. `cargo test` 会校验：源码里出现的每个 `type` 都已登记，且字典映射都指向真实产出的值。
