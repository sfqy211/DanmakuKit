import assert from "node:assert/strict";
import test from "node:test";
import {
  EVENT_KINDS,
  eventCategory,
  isActivityEvent,
  isBlockable,
  isDanmakuEventType,
  isGiftEvent,
  isSessionMarker,
  isSuperChat,
} from "../dist/events.js";

test("每个事件类型都有分类", () => {
  for (const kind of EVENT_KINDS) {
    const category = eventCategory(kind);
    assert.ok(
      category === "chat" || category === "gift" || category === "activity",
      `${kind} 的分类非法：${category}`
    );
  }
});

test("礼物类事件进礼物栏", () => {
  for (const kind of ["gift", "guard", "superChat", "redEnvelopeStart", "lotteryStart", "mvp"]) {
    assert.equal(eventCategory(kind), "gift", kind);
    assert.ok(isGiftEvent(kind), kind);
    assert.ok(!isActivityEvent(kind), kind);
  }
});

test("进场与点赞进活动栏", () => {
  for (const kind of ["entry", "like", "roomMeta", "watched", "onlineRank"]) {
    assert.equal(eventCategory(kind), "activity", kind);
    assert.ok(isActivityEvent(kind), kind);
    assert.ok(!isGiftEvent(kind), kind);
  }
});

test("正文与系统行进聊天栏", () => {
  for (const kind of ["danmaku", "notice", "recall", "live", "preparing", "system"]) {
    assert.equal(eventCategory(kind), "chat", kind);
  }
});

test("开播与下播是会话标记", () => {
  assert.ok(isSessionMarker("live"));
  assert.ok(isSessionMarker("preparing"));
  assert.ok(!isSessionMarker("danmaku"));
  // 会话标记不参与屏蔽过滤
  assert.ok(!isBlockable("live"));
  assert.ok(!isBlockable("preparing"));
  assert.ok(isBlockable("danmaku"));
  assert.ok(isBlockable("gift"));
});

test("系统与警告类不做屏蔽", () => {
  for (const kind of ["system", "liveWarning", "liveCutoff"]) {
    assert.ok(!isBlockable(kind), kind);
  }
});

test("醒目留言判定", () => {
  assert.ok(isSuperChat("superChat"));
  assert.ok(!isSuperChat("gift"));
});

test("运行时收窄只接受已知类型", () => {
  assert.ok(isDanmakuEventType("danmaku"));
  assert.ok(isDanmakuEventType("superChatDelete"));
  assert.ok(!isDanmakuEventType("unknown-event"));
  assert.ok(!isDanmakuEventType(null));
  assert.ok(!isDanmakuEventType(42));
});

test("事件类型集合覆盖全部 Rust 侧事件", () => {
  // 这些是相对早期版本新增的类型，确认没有退回旧集合
  for (const kind of [
    "superChatDelete",
    "recall",
    "onlineRank",
    "redEnvelopeStart",
    "roomMuteOn",
    "modAssign",
    "entryEffect",
  ]) {
    assert.ok(EVENT_KINDS.includes(kind), `缺少 ${kind}`);
  }
  // 不应重复
  assert.equal(new Set(EVENT_KINDS).size, EVENT_KINDS.length);
});
