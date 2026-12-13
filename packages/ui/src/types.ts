export interface Medal {
  name: string;
  level: number;
  /** 是否点亮（1=点亮, 0=熄灭） */
  isLight: number;
}

/** 事件类型定义在 `./events.ts`，与 Rust 侧字典同源。 */
import type { DanmakuEventType } from "./events.js";
export type { DanmakuEventType as DanmakuMessageType } from "./events.js";
/** 兼容旧命名：包内继续用 `DanmakuMessageType`。 */
type DanmakuMessageType = DanmakuEventType;

export interface LikeCountUpdatePayload {
  roomId: number;
  clickCount: number;
}

/**
 * b 豆表情包条目（`danmaku` 的 `extra.emots`）。
 *
 * Rust 侧只保留表情图片地址与宽高，键是表情 token；缺省宽高会输出成 null。
 */
export interface BmoteEmoticon {
  /** 已统一成 https 的图片地址 */
  url: string;
  width?: number | null;
  height?: number | null;
}

export interface InlineEmoticon {
  count?: number;
  descript?: string;
  emoji?: string;
  emoticonId?: number;
  /** B 站原始下发用 snake_case（`emoticon_id`），与 camelCase 同时存在时以 camelCase 为准 */
  emoticon_id?: number;
  emoticonUnique?: string;
  /** B 站原始下发用 snake_case（`emoticon_unique`），与 camelCase 同时存在时以 camelCase 为准 */
  emoticon_unique?: string;
  height?: number;
  url: string;
  width?: number;
}

export interface BigEmoticonOptions {
  emoticonUnique: string;
  /** B 站原始下发用 snake_case（`emoticon_unique`），与 camelCase 同时存在时以 camelCase 为准 */
  emoticon_unique?: string;
  url: string;
  width: number;
  height: number;
  isDynamic?: number;
  /** B 站原始下发用 snake_case（`is_dynamic`） */
  is_dynamic?: number;
  bulgeDisplay?: number;
  /** B 站原始下发用 snake_case（`bulge_display`） */
  bulge_display?: number;
  inPlayerArea?: number;
  /** B 站原始下发用 snake_case（`in_player_area`） */
  in_player_area?: number;
}

export interface DanmakuMessage {
  id: string;
  roomId: number;
  type: DanmakuMessageType;
  username: string;
  content: string;
  /** 醒目留言的外文/机翻文案（message_jpn / message_trans），无翻译时为空 */
  contentTrans?: string;
  /** 消息时间，Unix **秒**（Rust 侧已把各命令不统一的毫秒/微秒归一化） */
  timestamp: number;
  avatar?: string;
  medal?: Medal;
  wealthLevel?: number;
  price?: number;
  giftName?: string;
  count?: number;
  uid?: number;
  color?: number;
  guardLevel?: number;
  isAdmin?: boolean;
  dmType?: number;
  backgroundColor?: string;
  backgroundBottomColor?: string;
  backgroundPriceColor?: string;
  messageFontColor?: string;
  backgroundImage?: string;
  emots?: Record<string, InlineEmoticon>;
  /** b 豆表情包，键为表情 token（`danmaku` 的 `extra.emots`，与 `emots` 同源但只保留图片信息） */
  bmotes?: Record<string, BmoteEmoticon>;
  emoticonOptions?: BigEmoticonOptions;
  /** @回复的目标用户 UID */
  replyUid?: number;
  /** @回复的目标用户名 */
  replyUsername?: string;
  /** 高能榜排名（仅前 3 名） */
  contributionRank?: number;
  /**
   * 弹幕气泡渐变背景色，原始值使用 Android `#AARRGGBB` 顺序
   * （起始 / 结束 / 边框三档）。随 `DANMU_MSG` 的 `info[0][11]` 一起下发，
   * 无需额外请求；无气泡时缺省。
   */
  bubbleColor?: string;

  // ===== 以下字段来自 Rust 侧 `EventExtra`，按事件类型出现 =====

  /** 弹幕唯一识别 id，用于举报与回复（`danmaku`） */
  idStr?: string;
  /** 弹幕签名，配合 `idStr` 举报（`danmaku`） */
  sign?: string;
  /** 弹幕类型：0 普通，2 红包等自动弹幕（`danmaku`） */
  sendType?: number;
  /** 用户类型：0 普通，1 房管，100 主播（`danmaku`） */
  userType?: number;
  /** 老版用户直播等级（`danmaku`） */
  userLvl?: number;
  /** 是否为舰队指挥官（`danmaku`） */
  guardLeader?: boolean;
  /** 是否跨房弹幕（`danmaku`） */
  isMirror?: boolean;
  /** 用户名颜色（`#RRGGBB`）（`danmaku`） */
  nameColor?: string;

  /** `gold` 金瓜子 / `silver` 银瓜子（`gift`） */
  coinType?: string;
  /** 礼物动作名称，如「投喂」（`gift`） */
  giftAction?: string;
  giftIcon?: string;
  /** 当前用户包裹中剩余数量（`gift`） */
  giftRemain?: number;
  /** 礼物事务源：`Live` / `voice_chat_room`（`gift`） */
  bizSource?: string;
  /** 礼物接收方，多人连麦时与主播不同（`gift`） */
  receiver?: unknown;
  /** 盲盒信息（`gift`） */
  blindGift?: unknown;
  /** 特效时长（秒）（`gift` / `toast` / `mvp`） */
  duration?: number;

  toastType?: number;
  toastAmount?: number;
  toastAmountUnit?: string;
  toastName?: string;
  toastTotalCount?: number;
  toastId?: number;
  effectId?: number;

  /** SC 是否已被删除（`superChat`） */
  deleted?: boolean;
  scId?: number;
  scName?: string;
  scAmount?: number;
  /** 被删除的 SC id 列表（`superChatDelete`） */
  scIds?: number[];
  rate?: number;
  token?: string;
  transMark?: number;
  isAudited?: number;
  avatarFrame?: string;

  /** 交互行为：1 进场 2 关注 3 分享 4 特别关注 5 互相关注（`entry`） */
  action?: number;
  /** MVP/特效动作文案（`mvp` / `effectMessage`） */
  actionText?: string;
  /** 关注关系提示（`entry`） */
  relation?: unknown;
  textColor?: string;
  background?: string;
  backgroundAnimated?: string;
  business?: number;
  showAvatar?: number;
  showWealthMedal?: boolean;

  /** 弹幕撤回类型（`recall`） */
  recallType?: number;
  /** 被撤回弹幕的原始 id（`recall`） */
  targetId?: string;

  fans?: number;
  fansclub?: number;
  area?: string;
  parentArea?: string;
  /** 二级分区 ID，来自 `ROOM_CHANGE`（`roomName`）；名称可能重名，ID 不会 */
  areaId?: number;
  /** 一级分区 ID，来自 `ROOM_CHANGE`（`roomName`） */
  parentAreaId?: number;
  /** 看过人数（`watched`） */
  watched?: number;
  /** 在线观众数（`online`） */
  online?: number;
  /** 点赞总数（`likes`） */
  likes?: number;

  muteBy?: string;
  muteLevel?: number;
  muteLength?: number;
  /** 禁言操作者：1 房管，2 主播（`userBlock`） */
  operator?: number;
  /** 禁言到期时间（Unix 秒）（`userBlock`） */
  blockExpired?: number;
  validPeriod?: string;

  /** 被任命的房管 uid（`modAssign` / `modRevoke`） */
  mod?: number;
  /** 当前房管列表（`modList`） */
  mods?: number[];

  /** 富文本分段原始数据（`notice` / `effectMessage`） */
  messageRaw?: unknown;
  terminals?: number[];

  messageToJoin?: string;
  requirement?: string;
  rewardName?: string;
  rewardNum?: number;
  rewardImage?: string;
  giftCount?: number;
  giftId?: number;
  giftPrice?: number;

  /** 归一化价格（元）（`redEnvelopeStart` / `mvp`） */
  priceNormalized?: number;
  priceForUsers?: number;
  priceForStreamer?: number;
  icon?: string;
  /** 中奖名单 / 礼物列表（`lotteryResult` / `redEnvelope*`） */
  list?: unknown;
  rewards?: unknown;
  mvpAmount?: number;
  mvpIcon?: string;

  /** 是否是进入房间时补发的开播事件（`live`） */
  initial?: boolean;
  specialTypes?: unknown;

  /** 榜单类型（`onlineRank`） */
  rankType?: string;
}

export type EmoticonStyle = "hidden" | "text" | "image";

/** 金额档位配色：醒目留言与礼物共用金额六档，大航海按等级单独配色 */
export interface PriceColors {
  /** 醒目留言与礼物 ≤30 元 */
  scTier1: string;
  /** 醒目留言与礼物 31–50 元 */
  scTier2: string;
  /** 醒目留言与礼物 51–100 元 */
  scTier3: string;
  /** 醒目留言与礼物 101–500 元 */
  scTier4: string;
  /** 醒目留言与礼物 501–1000 元 */
  scTier5: string;
  /** 醒目留言与礼物 >1000 元 */
  scTier6: string;
  /** 总督 */
  guardGovernor: string;
  /** 提督 */
  guardAdmiral: string;
  /** 舰长 */
  guardCaptain: string;
}
