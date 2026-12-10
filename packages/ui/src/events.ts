/**
 * 弹幕事件的类型契约与分类规则。
 *
 * 与 Rust 侧 `danmaku-kit` 的 `DanmakuEvent::event_type` 一一对应：
 * `crates/danmaku-kit/data/laplace-events.json` 是同一份事实来源，
 * `scripts/build-event-dictionary.mjs` 生成后由 `cargo test` 校验不漂移。
 * 本文件新增类型时必须同步该字典，否则 `npm run check:events` 会失败。
 */

/** 全部事件类型。新增事件时同时更新 `EVENT_KINDS` 与 `EVENT_CATEGORY`。 */
export type DanmakuEventType =
  // —— 聊天与互动 ——
  | "danmaku"
  | "entry"
  | "entryEffect"
  | "effectMessage"
  | "like"
  | "likes"
  | "notice"
  | "recall"
  | "userBlock"
  // —— 礼物与交易 ——
  | "gift"
  | "guard"
  | "superChat"
  | "superChatDelete"
  | "redEnvelopeStart"
  | "redEnvelopeResult"
  | "lotteryStart"
  | "lotteryResult"
  | "mvp"
  // —— 房间状态 ——
  | "live"
  | "preparing"
  | "liveWarning"
  | "liveCutoff"
  | "roomName"
  | "roomMeta"
  | "roomMuteOn"
  | "roomMuteOff"
  | "watched"
  | "online"
  | "onlineRank"
  // —— 管理与系统 ——
  | "modAssign"
  | "modRevoke"
  | "modList"
  | "system";

/** 运行时枚举，顺序与上面的联合类型一致。 */
export const EVENT_KINDS = [
  "danmaku",
  "entry",
  "entryEffect",
  "effectMessage",
  "like",
  "likes",
  "notice",
  "recall",
  "userBlock",
  "gift",
  "guard",
  "superChat",
  "superChatDelete",
  "redEnvelopeStart",
  "redEnvelopeResult",
  "lotteryStart",
  "lotteryResult",
  "mvp",
  "live",
  "preparing",
  "liveWarning",
  "liveCutoff",
  "roomName",
  "roomMeta",
  "roomMuteOn",
  "roomMuteOff",
  "watched",
  "online",
  "onlineRank",
  "modAssign",
  "modRevoke",
  "modList",
  "system",
] as const satisfies readonly DanmakuEventType[];

/** 事件归类。UI 列表按这三类分栏展示。 */
export type DanmakuEventCategory = "chat" | "gift" | "activity";

const CATEGORY_BY_EVENT: Record<DanmakuEventType, DanmakuEventCategory> = {
  // 聊天与互动：正文栏
  danmaku: "chat",
  entry: "activity",
  entryEffect: "activity",
  effectMessage: "chat",
  like: "activity",
  likes: "activity",
  notice: "chat",
  recall: "chat",
  userBlock: "activity",
  // 礼物与交易：礼物栏
  gift: "gift",
  guard: "gift",
  superChat: "gift",
  superChatDelete: "gift",
  redEnvelopeStart: "gift",
  redEnvelopeResult: "gift",
  lotteryStart: "gift",
  lotteryResult: "gift",
  mvp: "gift",
  // 房间状态：正文栏里的系统行
  live: "chat",
  preparing: "chat",
  liveWarning: "chat",
  liveCutoff: "chat",
  roomName: "chat",
  roomMeta: "activity",
  roomMuteOn: "activity",
  roomMuteOff: "activity",
  watched: "activity",
  online: "activity",
  onlineRank: "activity",
  // 管理与系统
  modAssign: "activity",
  modRevoke: "activity",
  modList: "activity",
  system: "chat",
};

/**
 * 事件所属栏目。
 *
 * 与 DeskRadio 原有 store 的判定保持一致：
 * - `entry` / `like` 进活动栏
 * - `gift` / `superChat` / `guard` 进礼物栏
 * - 其余进正文栏
 * - 开播/下播视为系统标记，不做屏蔽过滤
 */
export function eventCategory(type: DanmakuEventType): DanmakuEventCategory {
  return CATEGORY_BY_EVENT[type] ?? "chat";
}

/** 是否是礼物类事件（礼物栏 + 计价规则共用）。 */
export function isGiftEvent(type: DanmakuEventType): boolean {
  return eventCategory(type) === "gift";
}

/** 是否是活动类事件（进场、点赞、订阅变更等）。 */
export function isActivityEvent(type: DanmakuEventType): boolean {
  return eventCategory(type) === "activity";
}

/**
 * 是否是开播/下播这类会话标记。
 *
 * 这类事件代表直播状态变化，不对应用户发言，屏蔽规则不应作用于它们。
 */
export function isSessionMarker(type: DanmakuEventType): boolean {
  return type === "live" || type === "preparing";
}

/** 是否需要按用户屏蔽过滤（会话标记与系统行不过滤）。 */
export function isBlockable(type: DanmakuEventType): boolean {
  return !isSessionMarker(type) && type !== "system" && type !== "liveWarning" && type !== "liveCutoff";
}

/** 是否是醒目留言（可能同时出现在礼物栏与正文栏）。 */
export function isSuperChat(type: DanmakuEventType): boolean {
  return type === "superChat";
}

const KIND_SET: ReadonlySet<string> = new Set(EVENT_KINDS);

/** 运行时收窄：判断任意字符串是否是已知事件类型。 */
export function isDanmakuEventType(value: unknown): value is DanmakuEventType {
  return typeof value === "string" && KIND_SET.has(value);
}
