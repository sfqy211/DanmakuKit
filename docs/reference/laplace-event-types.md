# LAPLACE Chat SDK 事件类型文档

> 来源：https://chat.laplace.live/event-types/
> 存档日期：2026-12-01
> 说明：由内置浏览器抓取 TypeDoc 页面并转换为 Markdown，共 53 个页面。

## 索引

- [@laplace.live/chat-sdk](https://chat.laplace.live/event-types/modules.html)
- [Interface EffectMessage](https://chat.laplace.live/event-types/interfaces/EffectMessage.html)
- [Interface EntryEffect](https://chat.laplace.live/event-types/interfaces/EntryEffect.html)
- [Interface Gift](https://chat.laplace.live/event-types/interfaces/Gift.html)
- [Interface Interaction](https://chat.laplace.live/event-types/interfaces/Interaction.html)
- [Interface LikeClick](https://chat.laplace.live/event-types/interfaces/LikeClick.html)
- [Interface LikesUpdate](https://chat.laplace.live/event-types/interfaces/LikesUpdate.html)
- [Interface LiveCutoff](https://chat.laplace.live/event-types/interfaces/LiveCutoff.html)
- [Interface LiveEnd](https://chat.laplace.live/event-types/interfaces/LiveEnd.html)
- [Interface LiveStart](https://chat.laplace.live/event-types/interfaces/LiveStart.html)
- [Interface LiveWarning](https://chat.laplace.live/event-types/interfaces/LiveWarning.html)
- [Interface LotteryResult](https://chat.laplace.live/event-types/interfaces/LotteryResult.html)
- [Interface LotteryStart](https://chat.laplace.live/event-types/interfaces/LotteryStart.html)
- [Interface Message](https://chat.laplace.live/event-types/interfaces/Message.html)
- [Interface ModAssign](https://chat.laplace.live/event-types/interfaces/ModAssign.html)
- [Interface ModList](https://chat.laplace.live/event-types/interfaces/ModList.html)
- [Interface ModRevoke](https://chat.laplace.live/event-types/interfaces/ModRevoke.html)
- [Interface Mvp](https://chat.laplace.live/event-types/interfaces/Mvp.html)
- [Interface Notice](https://chat.laplace.live/event-types/interfaces/Notice.html)
- [Interface OnlineRankUpdate](https://chat.laplace.live/event-types/interfaces/OnlineRankUpdate.html)
- [Interface OnlineRankV3](https://chat.laplace.live/event-types/interfaces/OnlineRankV3.html)
- [Interface OnlineRankV3_OnlineList](https://chat.laplace.live/event-types/interfaces/OnlineRankV3_OnlineList.html)
- [Interface OnlineRankV3_OnlineList_UInfo](https://chat.laplace.live/event-types/interfaces/OnlineRankV3_OnlineList_UInfo.html)
- [Interface OnlineRankV3_OnlineList_UInfo_Base](https://chat.laplace.live/event-types/interfaces/OnlineRankV3_OnlineList_UInfo_Base.html)
- [Interface OnlineRankV3_OnlineList_UInfo_Guard](https://chat.laplace.live/event-types/interfaces/OnlineRankV3_OnlineList_UInfo_Guard.html)
- [Interface OnlineUpdate](https://chat.laplace.live/event-types/interfaces/OnlineUpdate.html)
- [Interface RecallDanmaku](https://chat.laplace.live/event-types/interfaces/RecallDanmaku.html)
- [Interface RedEnvelopeResult](https://chat.laplace.live/event-types/interfaces/RedEnvelopeResult.html)
- [Interface RedEnvelopeStart](https://chat.laplace.live/event-types/interfaces/RedEnvelopeStart.html)
- [Interface RoomMetaUpdate](https://chat.laplace.live/event-types/interfaces/RoomMetaUpdate.html)
- [Interface RoomMuteOff](https://chat.laplace.live/event-types/interfaces/RoomMuteOff.html)
- [Interface RoomMuteOn](https://chat.laplace.live/event-types/interfaces/RoomMuteOn.html)
- [Interface RoomNameUpdate](https://chat.laplace.live/event-types/interfaces/RoomNameUpdate.html)
- [Interface SuperChat](https://chat.laplace.live/event-types/interfaces/SuperChat.html)
- [Interface SuperChatDelete](https://chat.laplace.live/event-types/interfaces/SuperChatDelete.html)
- [Interface System](https://chat.laplace.live/event-types/interfaces/System.html)
- [Interface Toast](https://chat.laplace.live/event-types/interfaces/Toast.html)
- [Interface UInfoAnon](https://chat.laplace.live/event-types/interfaces/UInfoAnon.html)
- [Interface UserBlock](https://chat.laplace.live/event-types/interfaces/UserBlock.html)
- [Interface WatchedUpdate](https://chat.laplace.live/event-types/interfaces/WatchedUpdate.html)
- [Type Alias Danmaku](https://chat.laplace.live/event-types/types/Danmaku.html)
- [Type Alias EffectDanmaku](https://chat.laplace.live/event-types/types/EffectDanmaku.html)
- [Type Alias LaplaceEvent](https://chat.laplace.live/event-types/types/LaplaceEvent.html)
- [Type Alias LaplaceEventGeneralGifts](https://chat.laplace.live/event-types/types/LaplaceEventGeneralGifts.html)
- [Type Alias LaplaceEventTypes](https://chat.laplace.live/event-types/types/LaplaceEventTypes.html)
- [Type Alias Live](https://chat.laplace.live/event-types/types/Live.html)
- [Type Alias OnlineRankV3](https://chat.laplace.live/event-types/types/OnlineRankV3.html)
- [Type Alias OnlineRankV3_OnlineList](https://chat.laplace.live/event-types/types/OnlineRankV3_OnlineList.html)
- [Type Alias OnlineRankV3_OnlineList_UInfo](https://chat.laplace.live/event-types/types/OnlineRankV3_OnlineList_UInfo.html)
- [Type Alias OnlineRankV3_OnlineList_UInfo_Base](https://chat.laplace.live/event-types/types/OnlineRankV3_OnlineList_UInfo_Base.html)
- [Type Alias OnlineRankV3_OnlineList_UInfo_Guard](https://chat.laplace.live/event-types/types/OnlineRankV3_OnlineList_UInfo_Guard.html)
- [Type Alias Preparing](https://chat.laplace.live/event-types/types/Preparing.html)
- [Type Alias UInfoAnon](https://chat.laplace.live/event-types/types/UInfoAnon.html)


---

# @laplace.live/chat-sdk

[EffectMessage](https://chat.laplace.live/event-types/interfaces/EffectMessage.html)

[EntryEffect](https://chat.laplace.live/event-types/interfaces/EntryEffect.html)

[Gift](https://chat.laplace.live/event-types/interfaces/Gift.html)

[Interaction](https://chat.laplace.live/event-types/interfaces/Interaction.html)

[LikeClick](https://chat.laplace.live/event-types/interfaces/LikeClick.html)

[LikesUpdate](https://chat.laplace.live/event-types/interfaces/LikesUpdate.html)

[LiveCutoff](https://chat.laplace.live/event-types/interfaces/LiveCutoff.html)

[LiveEnd](https://chat.laplace.live/event-types/interfaces/LiveEnd.html)

[LiveStart](https://chat.laplace.live/event-types/interfaces/LiveStart.html)

[LiveWarning](https://chat.laplace.live/event-types/interfaces/LiveWarning.html)

[LotteryResult](https://chat.laplace.live/event-types/interfaces/LotteryResult.html)

[LotteryStart](https://chat.laplace.live/event-types/interfaces/LotteryStart.html)

[Message](https://chat.laplace.live/event-types/interfaces/Message.html)

[ModAssign](https://chat.laplace.live/event-types/interfaces/ModAssign.html)

[ModList](https://chat.laplace.live/event-types/interfaces/ModList.html)

[ModRevoke](https://chat.laplace.live/event-types/interfaces/ModRevoke.html)

[Mvp](https://chat.laplace.live/event-types/interfaces/Mvp.html)

[Notice](https://chat.laplace.live/event-types/interfaces/Notice.html)

[OnlineRankUpdate](https://chat.laplace.live/event-types/interfaces/OnlineRankUpdate.html)

[OnlineRankV3](https://chat.laplace.live/event-types/interfaces/OnlineRankV3.html)

[OnlineRankV3_OnlineList](https://chat.laplace.live/event-types/interfaces/OnlineRankV3_OnlineList.html)

[OnlineRankV3_OnlineList_UInfo](https://chat.laplace.live/event-types/interfaces/OnlineRankV3_OnlineList_UInfo.html)

[OnlineRankV3_OnlineList_UInfo_Base](https://chat.laplace.live/event-types/interfaces/OnlineRankV3_OnlineList_UInfo_Base.html)

[OnlineRankV3_OnlineList_UInfo_Guard](https://chat.laplace.live/event-types/interfaces/OnlineRankV3_OnlineList_UInfo_Guard.html)

[OnlineUpdate](https://chat.laplace.live/event-types/interfaces/OnlineUpdate.html)

[RecallDanmaku](https://chat.laplace.live/event-types/interfaces/RecallDanmaku.html)

[RedEnvelopeResult](https://chat.laplace.live/event-types/interfaces/RedEnvelopeResult.html)

[RedEnvelopeStart](https://chat.laplace.live/event-types/interfaces/RedEnvelopeStart.html)

[RoomMetaUpdate](https://chat.laplace.live/event-types/interfaces/RoomMetaUpdate.html)

[RoomMuteOff](https://chat.laplace.live/event-types/interfaces/RoomMuteOff.html)

[RoomMuteOn](https://chat.laplace.live/event-types/interfaces/RoomMuteOn.html)

[RoomNameUpdate](https://chat.laplace.live/event-types/interfaces/RoomNameUpdate.html)

[SuperChat](https://chat.laplace.live/event-types/interfaces/SuperChat.html)

[SuperChatDelete](https://chat.laplace.live/event-types/interfaces/SuperChatDelete.html)

[System](https://chat.laplace.live/event-types/interfaces/System.html)

[Toast](https://chat.laplace.live/event-types/interfaces/Toast.html)

[UInfoAnon](https://chat.laplace.live/event-types/interfaces/UInfoAnon.html)

[UserBlock](https://chat.laplace.live/event-types/interfaces/UserBlock.html)

[WatchedUpdate](https://chat.laplace.live/event-types/interfaces/WatchedUpdate.html)

[Danmaku](https://chat.laplace.live/event-types/types/Danmaku.html)

[EffectDanmaku](https://chat.laplace.live/event-types/types/EffectDanmaku.html)

[LaplaceEvent](https://chat.laplace.live/event-types/types/LaplaceEvent.html)

[LaplaceEventGeneralGifts](https://chat.laplace.live/event-types/types/LaplaceEventGeneralGifts.html)

[LaplaceEventTypes](https://chat.laplace.live/event-types/types/LaplaceEventTypes.html)

[Live](https://chat.laplace.live/event-types/types/Live.html)

[OnlineRankV3](https://chat.laplace.live/event-types/types/OnlineRankV3.html)

[OnlineRankV3_OnlineList](https://chat.laplace.live/event-types/types/OnlineRankV3_OnlineList.html)

[OnlineRankV3_OnlineList_UInfo](https://chat.laplace.live/event-types/types/OnlineRankV3_OnlineList_UInfo.html)

[OnlineRankV3_OnlineList_UInfo_Base](https://chat.laplace.live/event-types/types/OnlineRankV3_OnlineList_UInfo_Base.html)

[OnlineRankV3_OnlineList_UInfo_Guard](https://chat.laplace.live/event-types/types/OnlineRankV3_OnlineList_UInfo_Guard.html)

[Preparing](https://chat.laplace.live/event-types/types/Preparing.html)

[UInfoAnon](https://chat.laplace.live/event-types/types/UInfoAnon.html)

---

# Interface EffectMessage

Message with effect

特效弹幕（例如春节时的 万福贺岁）。此事件用来触发弹幕聊天内容显示

#### See

BilibiliInternal.WebSocket.Prod.EFFECT_DANMAKU_MSG for the original version

```ts
interface EffectMessage {
  avatar: string;
  guardType: number;
  id: string;
  medal: FansMedal;
  message: string;
  messageRaw: { action: string;
  img: string;
  name: string;
  num: string;
  prefix: string;
  text: string;
  };
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "effect-message";
  uid: number;
  username: string;
  wealthMedalLevel: number;
}
```

### avatar

`avatar: string`

礼物会返回头像，直接使用以节约流量

### guardType

`guardType: number`

0: 白字 1: 总督 2: 提督 3: 舰长

### id

`id: string`

### medal

`medal: FansMedal`

### message

`message: string`

### messageRaw

`messageRaw: {    action: string;    img: string;    name: string;    num: string;    prefix: string;    text: string;}`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "effect-message"`

### uid

`uid: number`

用户 UID，匿名直播间中被打码的用户为由 `anon_uid` 派生的稳定负数

### username

`username: string`

### wealthMedalLevel

`wealthMedalLevel: number`

---

# Interface EntryEffect

Entry effect

进场特效

#### See

BilibiliInternal.WebSocket.Prod.ENTRY_EFFECT for the original version

```ts
interface EntryEffect {
  avatar: string;
  background: string;
  backgroundAnimated: string;
  business: number;
  duration: number;
  effectId: number;
  guardType: number;
  id: string;
  medal: FansMedal;
  message: string;
  nameColor: string;
  origin: number;
  originIdx: number;
  read: boolean;
  showAvatar: number;
  showWealthMedal: boolean;
  textColor: string;
  timestamp: number;
  timestampNormalized: number;
  type: "entry-effect";
  uid: number;
  username: string;
  wealthMedalLevel: number;
}
```

### avatar

`avatar: string`

### background

`background: string`

### backgroundAnimated

`backgroundAnimated: string`

动态背景，如果不存在则为空字符串 `""`

### business

`business: number`

用于区分不同事务的样式

### duration

`duration: number`

持续时间，秒

### effectId

`effectId: number`

### guardType

`guardType: number`

舰长状态：该用户在当前直播间的舰长状态

0: 白字 1: 总督 2: 提督 3: 舰长

### id

`id: string`

### medal

`medal: FansMedal`

用户当前佩戴的粉丝勋章/粉丝勋章

### message

`message: string`

### nameColor

`nameColor: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### showAvatar

`showAvatar: number`

### showWealthMedal

`showWealthMedal: boolean`

此处决定是否显示荣耀等级

个别背景，例如大航海，会在左侧显示内置图标，此时 `wealthy_info?.level` 为 `null`，但 `uinfo?.wealth?.level` 依然可以获得荣耀等级

因为我们的内置 `wealthMedalLevel` 从上述两个字段聚合判断荣耀等级，所以理论上 `wealthMedalLevel` 会永远显示荣耀等级，那么此处就需要一个额外字段来判断前端是否显示

#### Example

```
大航海背景 https://i0.hdslb.com/bfs/live/mlive/75e5cc5dc03c3ea8f2fd40d6833f9f11a8d26b88.png
```

#### Example

```
普通荣耀等级背景 https://i0.hdslb.com/bfs/live/mlive/19e7564ed9d466b02f341abfa979c6e38c2ffffb.png
```

### textColor

`textColor: string`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

Normalized timestamp from nanoseconds to milliseconds

### type

`type: "entry-effect"`

### uid

`uid: number`

用户 UID，匿名直播间中被打码的用户为由 `anon_uid` 派生的稳定负数

### username

`username: string`

### wealthMedalLevel

`wealthMedalLevel: number`

---

# Interface Gift

Gift

礼物

#### See

- BilibiliInternal.WebSocket.Prod.SEND_GIFT for the original version
- BilibiliInternal.WebSocket.Prod.SEND_GIFT_V2 for the new protobuf version
- BiliBilibiliInternal.WebSocket.OpenPlatform.LIVE_OPEN_PLATFORM_SEND_GIFT for the Open Platform version

```ts
interface Gift {
  avatar: string;
  bizSource: string;
  blindGift: SEND_GIFT_BLIND_GIFT | null;
  coinType: string;
  duration: number;
  giftAction: string;
  giftAmount: number;
  giftIcon: string;
  giftId: number;
  giftName: string;
  giftRemain: number;
  giftType: number;
  guardType: number;
  id: string;
  medal: FansMedal;
  message: string;
  origin: number;
  originIdx: number;
  price: number;
  priceNormalized: number;
  read: boolean;
  receiver: { master: { room_id: number;
  uid: number;
  uname: string } | null;
  uid: number;
  uname: string;
  };
  timestamp: number;
  timestampNormalized: number;
  type: "gift";
  uid: number;
  username: string;
  wealthMedalLevel: number;
}
```

### avatar

`avatar: string`

礼物会返回头像，直接使用以节约流量

### bizSource

`bizSource: string`

当前礼物所处的事务源

- 'Live' - 普通直播
- 'voice_chat_room' - 语音连麦，多人连麦时会影响 `receiver`，即 `receive_user_info`

### blindGift

`blindGift: SEND_GIFT_BLIND_GIFT | null`

### coinType

`coinType: string`

'gold': 金瓜子，现金购买 'silver': 银瓜子，兑换的礼物

### duration

`duration: number`

### giftAction

`giftAction: string`

礼物动作名称，投喂，etc.

### giftAmount

`giftAmount: number`

### giftIcon

`giftIcon: string`

Mar 26, 2025 之后加的，为了兼容之前的数据可能为空

### giftId

`giftId: number`

### giftName

`giftName: string`

### giftRemain

`giftRemain: number`

被投喂礼物在当前用户包裹中剩余多少 0 可能代表非包裹礼物（需购买礼物）

### giftType

`giftType: number`

未知，先预留

### guardType

`guardType: number`

0: 白字 1: 总督 2: 提督 3: 舰长

### id

`id: string`

礼物有可能会大量刷屏，因此 时间戳:房间:UID 可能会导致 React key 重复，因此需要额外 增加 `combo_total_coin` 来避免重复，在开放平台中，此字段为 `combo_info.combo_count * combo_info.combo_base_num`（连击次数 * 每次连击的礼物个数）

### medal

`medal: FansMedal`

### message

`message: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### price

`price: number`

包含了折扣（大航海折扣）后的礼物总价（单价 * 数量）

### priceNormalized

`priceNormalized: number`

实际货币单位的价格

### read

`read: boolean`

### receiver

`receiver: {    master: { room_id: number; uid: number; uname: string } | null;    uid: number;    uname: string;}`

当前礼物的接收方，多人连麦时会与当前主播不同，可从 `bizSource` 进行判断

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "gift"`

### uid

`uid: number`

用户 UID，匿名直播间中被打码的用户为由 `anon_uid` 派生的稳定负数

### username

`username: string`

### wealthMedalLevel

`wealthMedalLevel: number`

---

# Interface Interaction

Interaction

交互

#### See

- BilibiliInternal.WebSocket.Prod.INTERACT_WORD for the original data
- BilibiliInternal.WebSocket.Prod.INTERACT_WORD_V2 for the new protobuf version
- BilibiliInternal.WebSocket.OpenPlatform.LIVE_OPEN_PLATFORM_LIVE_ROOM_ENTER for the Open Platform version

```ts
interface Interaction {
  action: number;
  avatar: string;
  guardType: number;
  id: string;
  medal: FansMedal;
  origin: number;
  originIdx: number;
  read: boolean;
  relation: { icon: string;
  text: string;
  type: number };
  timestamp: number;
  timestampNormalized: number;
  type: "interaction";
  uid: number;
  username: string;
  wealthMedalLevel: number;
}
```

### action

`action: number`

交互行为

1: 进场 2: 关注 3: 分享 4: 特别关注 5: 互相关注

### avatar

`avatar: string`

### guardType

`guardType: number`

舰长状态：该用户在当前直播间的舰长状态

0: 白字 1: 总督 2: 提督 3: 舰长

### id

`id: string`

### medal

`medal: FansMedal`

用户当前佩戴的粉丝勋章/粉丝勋章

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### relation

`relation: { icon: string; text: string; type: number }`

### timestamp

`timestamp: number`

Raw timestamp in nanoseconds

### timestampNormalized

`timestampNormalized: number`

Normalized timestamp from nanoseconds to milliseconds

### type

`type: "interaction"`

### uid

`uid: number`

用户 UID，匿名直播间中被打码的用户为由 `anon_uid` 派生的稳定负数

### username

`username: string`

### wealthMedalLevel

`wealthMedalLevel: number`

---

# Interface LikeClick

Like click

点赞主播事件

#### See

- BilibiliInternal.WebSocket.Prod.LIKE_INFO_V3_CLICK for the original version
- BilibiliInternal.WebSocket.OpenPlatform.LIVE_OPEN_PLATFORM_LIKE for the Open Platform version

```ts
interface LikeClick {
  avatar: string;
  guardType?: number;
  id: string;
  medal: FansMedal;
  message: string;
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "like-click";
  uid: number;
  username: string;
}
```

### avatar

`avatar: string`

官方事件无头像，这个字段是给开放平台用的

### guardType

`guardType?: number`

### id

`id: string`

### medal

`medal: FansMedal`

用户当前佩戴的粉丝勋章/粉丝勋章

### message

`message: string`

文案：为主播点赞了

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "like-click"`

### uid

`uid: number`

用户 UID，匿名直播间中被打码的用户为由 `anon_uid` 派生的稳定负数

### username

`username: string`

用户名为空

---

# Interface LikesUpdate

Likes update

点赞人数变更，总的点赞更新

#### See

BilibiliInternal.WebSocket.Prod.LIKE_INFO_V3_UPDATE for the original version

```ts
interface LikesUpdate {
  id: string;
  likes: number;
  message: string;
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "likes-update";
  uid: number;
  username: string;
}
```

### id

`id: string`

### likes

`likes: number`

### message

`message: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "likes-update"`

### uid

`uid: number`

### username

`username: string`

---

# Interface LiveCutoff

Live cutoff

直播间被切断

#### See

BilibiliInternal.WebSocket.Prod.CUT_OFF for the original version

```ts
interface LiveCutoff {
  id: string;
  message: string;
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "live-cutoff";
  uid: number;
  username: string;
}
```

### id

`id: string`

### message

`message: string`

被切断的理由

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "live-cutoff"`

### uid

`uid: number`

被切断直播间的房间号

### username

`username: string`

用户名为空

---

# Interface LiveEnd

Live ends

直播间准备事件，触发此事件时通常代表主播已下播

#### See

BilibiliInternal.WebSocket.Prod.PREPARING for the original version

```ts
interface LiveEnd {
  id: string;
  message: string;
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "live-end";
  uid: number;
  username: string;
}
```

### id

`id: string`

### message

`message: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "live-end"`

### uid

`uid: number`

### username

`username: string`

---

# Interface LiveStart

Live starts

开播事件

#### See

BilibiliInternal.WebSocket.Prod.LIVE for the original version

```ts
interface LiveStart {
  id: string;
  initial?: boolean;
  message: string;
  origin: number;
  originIdx: number;
  read: boolean;
  specialTypes?: number[];
  timestamp: number;
  timestampNormalized: number;
  type: "live-start";
  uid: number;
  username: string;
}
```

### id

`id: string`

### initial

`initial?: boolean`

开播时，开播事件必会触发两次，通常情况下，第一次带 `live_time` 以及额外的 `special_types` 字段，第二次触发的则不带这两个字段

此额外字段用来判断是否为初始化的开播事件

### message

`message: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### specialTypes

`specialTypes?: number[]`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "live-start"`

### uid

`uid: number`

### username

`username: string`

---

# Interface LiveWarning

Live warning when live content is not allowed

直播间被警告

#### See

BilibiliInternal.WebSocket.Prod.WARNING for the original version

```ts
interface LiveWarning {
  id: string;
  message: string;
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "live-warning";
  uid: number;
  username: string;
}
```

### id

`id: string`

### message

`message: string`

被警告的理由

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "live-warning"`

### uid

`uid: number`

被警告直播间的房间号

### username

`username: string`

用户名为空

---

# Interface LotteryResult

Lottery result

天选时刻中奖结果

#### See

BilibiliInternal.WebSocket.Prod.ANCHOR_LOT_AWARD for the original version

```ts
interface LotteryResult {
  id: string;
  list: { color: number;
  face: string;
  level: number;
  uid: number;
  uname: string;
  }[];
  message: string;
  origin: number;
  originIdx: number;
  priceNormalized: number;
  read: boolean;
  rewardImage: string;
  rewardName: string;
  rewardNum: number;
  timestamp: number;
  timestampNormalized: number;
  type: "lottery-result";
  uid: number;
  username: string;
}
```

### id

`id: string`

由于要保存到数据库，此处如果 ts 设置为 Date.now() 会导致 LEF 的 id 与本地 id 不一致，最终出现重复事件

### list

`list: { color: number; face: string; level: number; uid: number; uname: string }[]`

#### Type Declaration

- color: number
- face: string
- level: number 粉丝勋章等级
- uid: number
- uname: string

### message

`message: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### priceNormalized

`priceNormalized: number`

为了让天选结果进入控制台礼物栏，此处增加价格字段

### read

`read: boolean`

### rewardImage

`rewardImage: string`

### rewardName

`rewardName: string`

### rewardNum

`rewardNum: number`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "lottery-result"`

### uid

`uid: number`

### username

`username: string`

---

# Interface LotteryStart

Lottery start

天选时刻开始

#### See

BilibiliInternal.WebSocket.Prod.ANCHOR_LOT_START for the original version

```ts
interface LotteryStart {
  duration: number;
  giftCount: number;
  giftId: number;
  giftName: string;
  giftPrice: number;
  giftPriceNormalized: number;
  id: string;
  message: string;
  messageToJoin: string;
  origin: number;
  originIdx: number;
  read: boolean;
  requirement: string;
  rewardImage: string;
  rewardName: string;
  rewardNum: number;
  timestamp: number;
  timestampNormalized: number;
  type: "lottery-start";
  uid: number;
  username: string;
}
```

### duration

`duration: number`

天选持续时间，秒

### giftCount

`giftCount: number`

### giftId

`giftId: number`

### giftName

`giftName: string`

### giftPrice

`giftPrice: number`

### giftPriceNormalized

`giftPriceNormalized: number`

### id

`id: string`

### message

`message: string`

艺术头像绘制：奶宝下午好

### messageToJoin

`messageToJoin: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### requirement

`requirement: string`

### rewardImage

`rewardImage: string`

### rewardName

`rewardName: string`

### rewardNum

`rewardNum: number`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "lottery-start"`

### uid

`uid: number`

### username

`username: string`

---

# Interface Message

General chat message

普通弹幕事件

#### See

- BilibiliInternal.WebSocket.Prod.DANMU_MSG for the original version
- BilibiliInternal.WebSocket.OpenPlatform.LIVE_OPEN_PLATFORM_DM for the Open Platform version

```ts
interface Message {
  avatar: string;
  bmotes?: SimpleEmotesList;
  currentRank: number;
  emote?: EmoteProps;
  guardLeader?: boolean;
  guardType: number;
  id: string;
  idStr: string;
  isMirror?: boolean;
  medal: FansMedal;
  message: string;
  nameColor: string;
  origin: number;
  originIdx: number;
  phoneVerified: number;
  read: boolean;
  reply: Partial<DanmakuReplyProps>;
  sendType: number;
  sign?: string;
  timestamp: number;
  timestampNormalized: number;
  type: "message";
  uid: number;
  userLvl: number;
  userLvlBorder: number;
  username: string;
  userType: number;
  wealthMedalLevel: number;
}
```

### avatar

`avatar: string`

### bmotes

`bmotes?: SimpleEmotesList`

b豆表情包

### currentRank

`currentRank: number`

本场直播的消费排名

### emote

`emote?: EmoteProps`

直播间表情

### guardLeader

`guardLeader?: boolean`

是否为舰队指挥官

#### Since

本站于 May 25, 2025 开始支持

### guardType

`guardType: number`

0: 白字 1: 总督 2: 提督 3: 舰长

### id

`id: string`

### idStr

`idStr: string`

弹幕唯一识别 id，用于举报、弹幕回复

TODO: 开放平台中可能等于 `data.data.msg_id`，需调查

### isMirror

`isMirror?: boolean`

是否是跨房弹幕，该功能疑似你b拍脑袋想出来的，你直接一个 ws 连接把全站直播事件都拉来算了，还方便看流水😅

通过独立 cmd `DANMU_MSG_MIRROR`（schema 与 `DANMU_MSG` 一致）或 `extra.is_mirror` 下发

#### Since

本站于 Sep 20, 2025 开始支持

### medal

`medal: FansMedal`

用户当前佩戴的粉丝勋章

### message

`message: string`

### nameColor

`nameColor: string`

### origin

`origin: number`

发送至哪个房间

### originIdx

`originIdx: number`

用于获取 `roomsId` 所在 index

### phoneVerified

`phoneVerified: number`

开放平台强制认为已认证

### read

`read: boolean`

### reply

`reply: Partial<DanmakuReplyProps>`

直播间内回复，无回复时会返回空对象

开放平台 Jan 19, 2025 之后官方开始支持😅

### sendType

`sendType: number`

弹幕类型，可判断是否是自动弹幕，用于屏蔽自动发送的弹幕（节奏风暴、红包、天选）

0: 普通弹幕 2: 红包弹幕

### sign

`sign?: string`

弹幕签名，配合 `idStr` 用于举报弹幕

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "message"`

### uid

`uid: number`

用户 UID，匿名直播间中被打码的用户为由 `anon_uid` 派生的稳定负数

### userLvl

`userLvl: number`

老版用户直播等级（UL），开放平台下此值一直为 0

### userLvlBorder

`userLvlBorder: number`

### username

`username: string`

### userType

`userType: number`

用户类型

- 0: 正常用户
- 1: 房管（当前房间）
- 100: 主播 - 该字段为 `LaplaceEvent` 自定义字段，由于官方并没有提供判断当前弹幕 是否为主播发送的弹幕的方法，因此需要通过外部 API 来获取用户的 UID（`roomInfo`）

2024-03-11 之后开放平台由 open_id 代替 uid，因此无法拿到是否为房管或者主播

### wealthMedalLevel

`wealthMedalLevel: number`

荣耀勋章等级，无等级为 `0`

开放平台 Jan 19, 2025 之后官方开始支持😅

---

# Interface ModAssign

Mod assign when a user is assigned as a moderator of current room

新增房管

#### See

BilibiliInternal.WebSocket.Prod.room_admin_entrance for the original version

```ts
interface ModAssign {
  id: string;
  message: string;
  mod: number;
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "mod-assign";
  uid: number;
}
```

### id

`id: string`

### message

`message: string`

### mod

`mod: number`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "mod-assign"`

### uid

`uid: number`

---

# Interface ModList

Mod list brodcasts when `room_admin_entrance` is triggered

房管列表，只有在新增房管 `room_admin_entrance` 时会触发，用于让前端给房管用户增加标记

#### See

BilibiliInternal.WebSocket.Prod.ROOM_ADMINS for the original version

```ts
interface ModList {
  id: string;
  message: string;
  mods: number[];
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "mod-list";
  uid: number;
}
```

### id

`id: string`

### message

`message: string`

### mods

`mods: number[]`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "mod-list"`

### uid

`uid: number`

---

# Interface ModRevoke

Mod revoke when a user is revoked as a moderator of current room

撤销房管

#### See

BilibiliInternal.WebSocket.Prod.ROOM_ADMIN_REVOKE for the original version

```ts
interface ModRevoke {
  id: string;
  message: string;
  mod: number;
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "mod-revoke";
  uid: number;
}
```

### id

`id: string`

### message

`message: string`

### mod

`mod: number`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "mod-revoke"`

### uid

`uid: number`

---

# Interface Mvp

MVP, a special gift event

守护圣法师x7天事件

#### See

BilibiliInternal.WebSocket.Prod.USER_VIRTUAL_MVP for the original version

#### Deprecated

Bilibili no longer uses this ridiculous gift 😅

```ts
interface Mvp {
  action: string;
  duration: number;
  effectId: number;
  guardType: number;
  id: string;
  message: string;
  mvpAmount: number;
  mvpIcon: string;
  origin: number;
  originIdx: number;
  price: number;
  priceNormalized: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "mvp";
  uid: number;
  username: string;
}
```

### action

`action: string`

文案：解锁

### duration

`duration: number`

### effectId

`effectId: number`

### guardType

`guardType: number`

当前主播的大航海等级

### id

`id: string`

### message

`message: string`

文案：守护圣法师x7天

### mvpAmount

`mvpAmount: number`

礼物数量

### mvpIcon

`mvpIcon: string`

礼物图标

### origin

`origin: number`

### originIdx

`originIdx: number`

### price

`price: number`

礼物价格

### priceNormalized

`priceNormalized: number`

实际货币单位的价格

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "mvp"`

### uid

`uid: number`

### username

`username: string`

用户名为空

---

# Interface Notice

General notice event

通用通知事件 可以是大乱斗、礼物公告等各种通知：

礼物通告：

```
[{"font_color":"#FB7299","text":"xxx在元气赏中五连抽！送出了好多礼物！","type":1}]
```

干杯之旅礼物，Nov 22, 2024 左右添加的礼物事件😅

```
[  {    type: 1,    font_color: '#FF7373',    text: 'スパラノイア',  },  {    type: 1,    font_color: '#99A5AE',    text: '投喂',  },  {    type: 1,    font_color: '#FF7373',    text: '干杯之旅',  },]
```

#### See

BilibiliInternal.WebSocket.Prod.COMMON_NOTICE_DANMAKU for the original version

```ts
interface Notice {
  id: string;
  message: string;
  messageRaw: NoticeSegment[];
  origin: number;
  originIdx: number;
  read: boolean;
  terminals: number[];
  timestamp: number;
  timestampNormalized: number;
  type: "notice";
  uid: number;
  username: string;
}
```

### id

`id: string`

### message

`message: string`

### messageRaw

`messageRaw: NoticeSegment[]`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### terminals

`terminals: number[]`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "notice"`

### uid

`uid: number`

### username

`username: string`

---

# Interface OnlineRankUpdate

Leaderboard of the online viewers

高能用户列表

#### See

- BilibiliInternal.WebSocket.Prod.ONLINE_RANK_V2 for the original version
- BilibiliInternal.WebSocket.Prod.ONLINE_RANK_V3 for the original version

```ts
interface OnlineRankUpdate {
  avatar?: string;
  id: string;
  list: OnlineRankV3_OnlineList[];
  message: string;
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "online-rank-update";
  uid: number;
  username: string;
}
```

### avatar

`avatar?: string`

这个字段从 b 站的 ws 中并不会返回。增加此字段是用于让 DashboardUserMetaInfo 组件 在传入 event 时可以显示头像，因此特殊处理

### id

`id: string`

### list

`list: OnlineRankV3_OnlineList[]`

匿名直播间中被打码用户的 `uid` 为由 `uinfo.anon.anon_uid` 派生的稳定负数

### message

`message: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "online-rank-update"`

### uid

`uid: number`

### username

`username: string`

---

# Interface OnlineRankV3

高能用户列表 v3

#### Since

Jul 5, 2025

```ts
interface OnlineRankV3 {
  online_list: OnlineRankV3_OnlineList[];
  rank_type: string;
}
```

### online_list

`online_list: OnlineRankV3_OnlineList[]`

### rank_type

`rank_type: string`

#### Example

```
online_rank
```

---

# Interface OnlineRankV3_OnlineList

```ts
interface OnlineRankV3_OnlineList {
  face: string;
  guard_level?: number;
  is_mystery?: boolean;
  rank: number;
  score: string;
  uid: number;
  uinfo?: OnlineRankV3_OnlineList_UInfo;
  uname: string;
}
```

### face

`face: string`

### guard_level

`guard_level?: number`

### is_mystery

`is_mystery?: boolean`

### rank

`rank: number`

当前排名

### score

`score: string`

贡献值，打赏电池数，string 格式😅

### uid

`uid: number`

### uinfo

`uinfo?: OnlineRankV3_OnlineList_UInfo`

UInfo

### uname

`uname: string`

---

# Interface OnlineRankV3_OnlineList_UInfo

```ts
interface OnlineRankV3_OnlineList_UInfo {
  anon?: UInfoAnon;
  base: OnlineRankV3_OnlineList_UInfo_Base | undefined;
  guard?: OnlineRankV3_OnlineList_UInfo_Guard;
  uid: number;
}
```

### anon

`anon?: UInfoAnon`

### base

`base: OnlineRankV3_OnlineList_UInfo_Base | undefined`

### guard

`guard?: OnlineRankV3_OnlineList_UInfo_Guard`

### uid

`uid: number`

---

# Interface OnlineRankV3_OnlineList_UInfo_Base

```ts
interface OnlineRankV3_OnlineList_UInfo_Base {
  face: string;
  is_mystery: boolean;
  name: string;
  name_color: number;
}
```

### face

`face: string`

### is_mystery

`is_mystery: boolean`

### name

`name: string`

### name_color

`name_color: number`

---

# Interface OnlineRankV3_OnlineList_UInfo_Guard

```ts
interface OnlineRankV3_OnlineList_UInfo_Guard {
  expired_str: string;
  level: number;
}
```

### expired_str

`expired_str: string`

#### Example

```
2025-08-30 23:59:59
```

### level

`level: number`

---

# Interface OnlineUpdate

Online count update (fake viewers count, always higher than real viewers😅)

在线人数更新

#### See

BilibiliInternal.WebSocket.Prod.ONLINE_RANK_COUNT for the original version

```ts
interface OnlineUpdate {
  count: number;
  id: string;
  message: string;
  online: number;
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "online-update";
  uid: number;
  username: string;
}
```

### count

`count: number`

### id

`id: string`

### message

`message: string`

### online

`online: number`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "online-update"`

### uid

`uid: number`

### username

`username: string`

---

# Interface RecallDanmaku

Message recall by system when a message is possibly inappropriate

弹幕撤回事件

#### See

BilibiliInternal.WebSocket.Prod.RECALL_DANMU_MSG for the original version

```ts
interface RecallDanmaku {
  id: string;
  message: string;
  origin: number;
  originIdx: number;
  read: boolean;
  recallType: number;
  timestamp: number;
  timestampNormalized: number;
  type: "message-recall";
  uid: number;
  username: string;
}
```

### id

`id: string`

### message

`message: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### recallType

`recallType: number`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "message-recall"`

### uid

`uid: number`

### username

`username: string`

---

# Interface RedEnvelopeResult

Red envelope result

红包中奖结果

#### See

- BilibiliInternal.WebSocket.Prod.POPULARITY_RED_POCKET_WINNER_LIST for the original version
- BilibiliInternal.WebSocket.Prod.POPULARITY_RED_POCKET_V2_WINNER_LIST for the original version

```ts
interface RedEnvelopeResult {
  id: string;
  list: RedEnvelopeResultV2WinnerItem[];
  message: string;
  origin: number;
  originIdx: number;
  priceNormalized: number;
  read: boolean;
  rewards: { [key: string]: RedEnvelopeResultRewardsItem };
  timestamp: number;
  timestampNormalized: number;
  type: "red-envelope-result";
  uid: number;
  username: string;
}
```

### id

`id: string`

由于要保存到数据库，此处如果 ts 设置为 Date.now() 会导致 LEF 的 id 与本地 id 不一致，最终出现重复事件

### list

`list: RedEnvelopeResultV2WinnerItem[]`

### message

`message: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### priceNormalized

`priceNormalized: number`

为了让抽奖结果进入控制台礼物栏，此处增加价格字段

### read

`read: boolean`

### rewards

`rewards: { [key: string]: RedEnvelopeResultRewardsItem }`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "red-envelope-result"`

### uid

`uid: number`

### username

`username: string`

---

# Interface RedEnvelopeStart

Red envelope start when viewers send red envelopes in current room

红包发送事件

#### See

- BilibiliInternal.WebSocket.Prod.POPULARITY_RED_POCKET_START for the original version
- BilibiliInternal.WebSocket.Prod.POPULARITY_RED_POCKET_V2_START for the original version

```ts
interface RedEnvelopeStart {
  avatar: string;
  duration: number;
  icon: string;
  id: string;
  list: RedEnvelopeRewardsItem[];
  message: string;
  origin: number;
  originIdx: number;
  price: number;
  priceForStreamer: number;
  priceForUsers: number;
  priceNormalized: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "red-envelope-start";
  uid: number;
  username: string;
}
```

### avatar

`avatar: string`

### duration

`duration: number`

红包持续时间，秒

### icon

`icon: string`

### id

`id: string`

### list

`list: RedEnvelopeRewardsItem[]`

礼物列表

### message

`message: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### price

`price: number`

### priceForStreamer

`priceForStreamer: number`

### priceForUsers

`priceForUsers: number`

用于抽奖的金额，为发红包用户发放金额的 80%（20% 归主播）

### priceNormalized

`priceNormalized: number`

主播实际到手的金额（20%） Jan 17, 2025, 9:37 PM: 目前红包主播不参与分成😅没抽掉的礼物也不会退钱，会变成对应礼物退回到发送者

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "red-envelope-start"`

### uid

`uid: number`

用户 UID，匿名直播间中被打码的用户为由 `anon_uid` 派生的稳定负数

### username

`username: string`

---

# Interface RoomMetaUpdate

Room meta update, can be used to get real-time fans count and fans club count

直播间基本信息更新，可用于获取实时粉丝数、粉丝团人数

#### See

BilibiliInternal.WebSocket.Prod.ROOM_REAL_TIME_MESSAGE_UPDATE for the original version

```ts
interface RoomMetaUpdate {
  fans: number;
  fansclub: number;
  id: string;
  message: string;
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "room-meta-update";
  uid: number;
  username: string;
}
```

### fans

`fans: number`

### fansclub

`fansclub: number`

### id

`id: string`

### message

`message: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "room-meta-update"`

### uid

`uid: number`

### username

`username: string`

---

# Interface RoomMuteOff

Room mute off when the streamer turns off the room mute feature

关闭直播间禁言

#### See

BilibiliInternal.WebSocket.Prod.ROOM_SILENT_OFF for the original version

```ts
interface RoomMuteOff {
  id: string;
  message: string;
  muteBy: string;
  muteLength: number;
  muteLevel: number;
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "room-mute-off";
  uid: number;
  username: string;
}
```

### id

`id: string`

### message

`message: string`

#### Example

```
'[系统]: 主播取消了房间禁言'
```

### muteBy

`muteBy: string`

通常为空

### muteLength

`muteLength: number`

通常为 0

### muteLevel

`muteLevel: number`

通常为 0

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "room-mute-off"`

### uid

`uid: number`

### username

`username: string`

---

# Interface RoomMuteOn

Room mute on when the streamer turns on the room mute feature

开启直播间禁言

#### See

BilibiliInternal.WebSocket.Prod.ROOM_SILENT_ON for the original version

```ts
interface RoomMuteOn {
  id: string;
  message: string;
  muteBy: string;
  muteLength: number;
  muteLevel: number;
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "room-mute-on";
  uid: number;
  username: string;
}
```

### id

`id: string`

### message

`message: string`

#### Example

```
'[系统]: 主播对荣耀等级1级以下的用户开启了禁言'
```

### muteBy

`muteBy: string`

禁言类型：

- `all` 主播对全部用户开启了禁言
- `level` 用户等级（已退出历史舞台）
- `wealth` 荣耀等级
- `medal` 粉丝勋章等级
- `member` 主播对除房管外的用户开启了禁言
- `follow` 非本房粉丝的用户开启了禁言

### muteLength

`muteLength: number`

禁言时长，`-1` 时为永久禁言，unix 时间戳时为限时禁言

### muteLevel

`muteLevel: number`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "room-mute-on"`

### uid

`uid: number`

### username

`username: string`

---

# Interface RoomNameUpdate

Room name update

直播间标题变更

#### See

BilibiliInternal.WebSocket.Prod.ROOM_CHANGE for the original version

```ts
interface RoomNameUpdate {
  area: string;
  id: string;
  message: string;
  origin: number;
  originIdx: number;
  parentArea: string;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "room-name-update";
  uid: number;
  username: string;
}
```

### area

`area: string`

### id

`id: string`

### message

`message: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### parentArea

`parentArea: string`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "room-name-update"`

### uid

`uid: number`

### username

`username: string`

---

# Interface SuperChat

Super chat message

醒目留言

#### See

- BilibiliInternal.WebSocket.Prod.SUPER_CHAT_MESSAGE for the original version
- BilibiliInternal.WebSocket.OpenPlatform.LIVE_OPEN_PLATFORM_SUPER_CHAT for the Open Platform version

```ts
interface SuperChat {
  avatar: string;
  avatarFrame: string;
  deleted: boolean;
  duration: number;
  guardBackground: string;
  guardType: number;
  id: string;
  isAudited: number;
  medal: FansMedal;
  message: string;
  messageColor: string;
  messageTrans: string;
  origin: number;
  originIdx: number;
  price: number;
  priceNormalized: number;
  rate: number;
  read: boolean;
  scAmount: number;
  scId: number;
  scName: string;
  timestamp: number;
  timestampNormalized: number;
  token: string;
  transMark: number;
  type: "superchat";
  uid: number;
  username: string;
}
```

### avatar

`avatar: string`

### avatarFrame

`avatarFrame: string`

### deleted

`deleted: boolean`

该 SC 是否被删除，由 `SUPER_CHAT_MESSAGE_DELETE` 事件触发

### duration

`duration: number`

How long this SC will appear in seconds

### guardBackground

`guardBackground: string`

### guardType

`guardType: number`

0: 白字 1: 总督 2: 提督 3: 舰长

### id

`id: string`

在极端情况下，例如直播间开启了全员 SC 审核，那么会导致 id 重复，因此需要从 `data.id` 中获取唯一识别符，在开放平台中为 `data.message_id`

### isAudited

`isAudited: number`

是否是被审核过的 SC

- 0: 无审核
- 1: 已审核

### medal

`medal: FansMedal`

Color in HEX

### message

`message: string`

### messageColor

`messageColor: string`

Message color in HEX format

### messageTrans

`messageTrans: string`

SC 翻译正文

用户勾选翻译的话可用，目前为日文

如果直播间见开启了 SC 全局审核，那么所有的 SC 都会自动附上翻译，需要通过 `transMark` 判断 是否真的开启了 SC 翻译

### origin

`origin: number`

### originIdx

`originIdx: number`

### price

`price: number`

### priceNormalized

`priceNormalized: number`

实际货币单位的价格

### rate

`rate: number`

未知

### read

`read: boolean`

### scAmount

`scAmount: number`

### scId

`scId: number`

### scName

`scName: string`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### token

`token: string`

举报 SC 时会用到

### transMark

`transMark: number`

是否开启翻译

- 0: 未开启翻译
- 1: 已开启翻译

### type

`type: "superchat"`

### uid

`uid: number`

用户 UID，匿名直播间中被打码的用户为由 `anon_uid` 派生的稳定负数

### username

`username: string`

---

# Interface SuperChatDelete

Super chat delete triggers when a super chat message is deleted by mods or the streamer

醒目留言被删除

#### See

BilibiliInternal.WebSocket.Prod.SUPER_CHAT_MESSAGE_DELETE for the original version

```ts
interface SuperChatDelete {
  id: string;
  origin: number;
  originIdx: number;
  read: boolean;
  scIds: number[];
  timestamp: number;
  timestampNormalized: number;
  type: "superchat-delete";
  uid: number;
  username: string;
}
```

### id

`id: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### scIds

`scIds: number[]`

被删除的 SC ID，对应 `SuperChat` 中的 `scId`（`gift_id`）

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "superchat-delete"`

### uid

`uid: number`

### username

`username: string`

---

# Interface System

Internal system message used by LAPLACE Chat

内部系统消息

#### See

LaplaceInternal.WebSocket.Prod.SYSTEM_MSG for the original version

```ts
interface System {
  id: string;
  message: string;
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "system";
  uid: number;
  username: string;
}
```

### id

`id: string`

### message

`message: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "system"`

### uid

`uid: number`

### username

`username: string`

---

# Interface Toast

Toast message

大航海事件，包括续费、开通

#### See

- BilibiliInternal.WebSocket.Prod.USER_TOAST_MSG for the original version
- BilibiliInternal.WebSocket.Prod.USER_TOAST_MSG_V2 for the original version
- BilibiliInternal.WebSocket.OpenPlatform.LIVE_OPEN_PLATFORM_GUARD for the Open Platform version

```ts
interface Toast {
  avatar: string;
  color: string;
  duration: number;
  effectId: number;
  id: string;
  message: string;
  mockPrice: boolean;
  origin: number;
  originIdx: number;
  price: number;
  priceNormalized: number;
  read: boolean;
  stableKey?: string;
  timestamp: number;
  timestampNormalized: number;
  toastAmount: number;
  toastAmountUnit: string;
  toastId: number;
  toastName: string;
  toastTotalCount: number;
  toastType: number;
  type: "toast";
  uid: number;
  username: string;
}
```

### avatar

`avatar: string`

官方事件无头像，这个字段是给开放平台用的

### color

`color: string`

### duration

`duration: number`

### effectId

`effectId: number`

用来触发礼物特效 id

### id

`id: string`

### message

`message: string`

- `toast_msg`: <%アイノラパス%> 续费了舰长，今天是TA陪伴主播的第322天
- `toast_msg`: <%スパラノイア%>续费了舰长1*8天
- `role_name`: 大航海名称，舰长、提督、总督

### mockPrice

`mockPrice: boolean`

官方事件可以获取到舰长价格，此字段给开放平台用

#### Deprecated

开放平台已可以获取价格字段

### origin

`origin: number`

### originIdx

`originIdx: number`

### price

`price: number`

大航海价格

开放平台 Mar 17, 2024 之后本站支持大航海价格，api 那边不知道什么时候加的😅

### priceNormalized

`priceNormalized: number`

实际货币单位的价格

### read

`read: boolean`

### stableKey

`stableKey?: string`

稳定 key，用于避免重复事件

首次由 Toast 事件引入，由于你b开始在上舰时会自动触发一个额外赠送天数，目前的 id 构建方法会导致 额外赠送天数的事件 id 与真实上舰长事件的 id 重复。虽然很容易通过额外的字段避免重复，但是在 开放平台下这些字段存在，为了兼容控制台并且保证 OBS 模式下可以正常显示，额外引入 stableKey 给 OBS 模式用

#### Since

Oct 24, 2025

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### toastAmount

`toastAmount: number`

大航海数量，盲盒时该数量依然为 1

### toastAmountUnit

`toastAmountUnit: string`

单位，月、年，盲盒时该单位为 `*8天`、`*15天`、etc

### toastId

`toastId: number`

#### Deprecated

没什么用途

### toastName

`toastName: string`

大航海名称，舰长，etc.

### toastTotalCount

`toastTotalCount: number`

当前主播大航海总数，用于判断是否是千舰、万舰，而从使用特殊主题

### toastType

`toastType: number`

0: 白字 1: 总督 2: 提督 3: 舰长

### type

`type: "toast"`

### uid

`uid: number`

用户 UID，匿名直播间中被打码的用户为由 `anon_uid` 派生的稳定负数

### username

`username: string`

---

# Interface UInfoAnon

匿名直播间（主播手动开启）中被打码用户的身份，JSON 事件中为 `uinfo.anon` 即官方 `bilibili.live.common.proto.user_dagw.Anon`，各事件共用的 UserInfo field 9

#### Since

发现于 Oct 11, 2026

```ts
interface UInfoAnon {
  anon_key_ver: string;
  anon_uid: string;
  masked: boolean;
  type: number;
  uinfo_cipher: string;
}
```

### anon_key_ver

`anon_key_ver: string`

密钥版本，疑似为 RA_{房间号}_{版本}

#### Example

```
RA_1936499600_1
```

### anon_uid

`anon_uid: string`

匿名身份，疑似在同一房间内稳定

#### Example

```
RA_Xinm3W15txfNr7MfT8TouDYFbqh1c4FiPccd1GArb9e
```

### masked

`masked: boolean`

### type

`type: number`

#### Example

```
1
```

### uinfo_cipher

`uinfo_cipher: string`

base64(12 字节 IV + AES-GCM 密文与 tag)，用对应版本的 ROOM_ANON_KEY 解密为 {"uid":…,"uname":"…"}

---

# Interface UserBlock

User block event when a specific user is blocked by the streamer or mods

指定观众禁言，该事件大概在 2025 六月的某一天（具体日期懒得翻日志了）后只有下列情形会显示：

- 主播本人拿到的事件流
- 房管拿到的事件流
- 被禁言用户本人拿到的事件流

在此之后，其他观众无法再次拿到此事件😅

#### See

BilibiliInternal.WebSocket.Prod.ROOM_BLOCK_MSG for the original version

```ts
interface UserBlock {
  blockExpired?: number;
  id: string;
  operator: 1 | 2;
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "user-block";
  uid: number;
  username: string;
  vaildPeriod?: string;
}
```

### blockExpired

`blockExpired?: number`

Block expiration timestamp in milliseconds

### id

`id: string`

### operator

`operator: 1 | 2`

1: moderator 2: streamer

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "user-block"`

### uid

`uid: number`

### username

`username: string`

### vaildPeriod

`vaildPeriod?: string`

---

# Interface WatchedUpdate

Watched count update

直播间观看人数变更

#### See

BilibiliInternal.WebSocket.Prod.WATCHED_CHANGE for the original version

```ts
interface WatchedUpdate {
  id: string;
  message: string;
  origin: number;
  originIdx: number;
  read: boolean;
  timestamp: number;
  timestampNormalized: number;
  type: "watched-update";
  uid: number;
  username: string;
  watched: number;
}
```

### id

`id: string`

### message

`message: string`

### origin

`origin: number`

### originIdx

`originIdx: number`

### read

`read: boolean`

### timestamp

`timestamp: number`

### timestampNormalized

`timestampNormalized: number`

### type

`type: "watched-update"`

### uid

`uid: number`

### username

`username: string`

### watched

`watched: number`

---

# Type Alias Danmaku

```ts
Danmaku: Message
```

#### Deprecated

Use `Message` instead

---

# Type Alias EffectDanmaku

```ts
EffectDanmaku: EffectMessage
```

#### Deprecated

Use `EffectMessage` instead

---

# Type Alias LaplaceEvent

```ts
LaplaceEvent: | LaplaceEventGeneralGifts | System | Interaction | EntryEffect | Message | SuperChatDelete | UserBlock | LiveWarning | LiveCutoff | LikeClick | RedEnvelopeResult | LotteryStart | LotteryResult | RoomNameUpdate | RoomMuteOn | RoomMuteOff | WatchedUpdate | LikesUpdate | OnlineUpdate | LiveStart | LiveEnd | Live | Preparing | Notice | EffectMessage | OnlineRankUpdate | RecallDanmaku | RoomMetaUpdate | ModAssign | ModRevoke | ModList
```

---

# Type Alias LaplaceEventGeneralGifts

```ts
LaplaceEventGeneralGifts: Toast | Gift | SuperChat | Mvp | RedEnvelopeStart
```

General event parsed from bilibili WebSocket raw data Use a custom name instead of `Event` to avoid confusion with Node.js Event

---

# Type Alias LaplaceEventTypes

```ts
LaplaceEventTypes: LaplaceEvent["type"]
```

---

# Type Alias Live

```ts
Live: Omit<LiveStart, "type"> & {
  type: "live"
}
```

#### Deprecated

Use `'live-start'` instead

---

# Type Alias OnlineRankV3

```ts
OnlineRankV3: MessageFns<OnlineRankV3>
```

---

# Type Alias OnlineRankV3_OnlineList

```ts
OnlineRankV3_OnlineList: MessageFns<OnlineRankV3_OnlineList>
```

---

# Type Alias OnlineRankV3_OnlineList_UInfo

```ts
OnlineRankV3_OnlineList_UInfo: MessageFns<OnlineRankV3_OnlineList_UInfo>
```

---

# Type Alias OnlineRankV3_OnlineList_UInfo_Base

```ts
OnlineRankV3_OnlineList_UInfo_Base: MessageFns< OnlineRankV3_OnlineList_UInfo_Base,>
```

---

# Type Alias OnlineRankV3_OnlineList_UInfo_Guard

```ts
OnlineRankV3_OnlineList_UInfo_Guard: MessageFns< OnlineRankV3_OnlineList_UInfo_Guard,>
```

---

# Type Alias Preparing

```ts
Preparing: Omit<LiveEnd, "type"> & {
  type: "preparing"
}
```

#### Deprecated

Use `'live-end'` instead

---

# Type Alias UInfoAnon

```ts
UInfoAnon: MessageFns<UInfoAnon>
```

<!-- ZCODE-EVENT-TYPES-ARCHIVE:2026-12-01:53 -->
