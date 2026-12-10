import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import test from "node:test";

/**
 * 跨语言契约校验。
 *
 * 这些期望值由 Rust 侧 `crates/danmaku-kit/src/identity.rs` 与
 * `src/timeline.rs` 的单元测试固定。两端算法必须逐字节一致，否则同一场
 * 直播由不同节点录制时，云端会把同一条消息当成两条。
 */

const FINGERPRINT_SCHEMA = "danmaku-v1";

/** 与 Rust `identity::fingerprint_payload` 相同的序列化方式：JSON 数组。 */
function fingerprintPayload(roomId, eventTsMs, authorId, text) {
  return JSON.stringify([FINGERPRINT_SCHEMA, roomId, eventTsMs, authorId, text]);
}

function shortHash(input) {
  return createHash("sha256").update(input).digest("hex").slice(0, 32);
}

function messageId(nativeId, roomId, eventTsMs, authorId, text) {
  if (nativeId && nativeId !== "0") {
    return `dm:${nativeId}`;
  }
  return `fp:${shortHash(fingerprintPayload(roomId, eventTsMs, authorId, text))}`;
}

/** 与 Rust `timeline::to_unix_millis` 相同的分档。 */
function toUnixMillis(raw) {
  if (raw <= 0) return null;
  let millis;
  if (raw >= 100_000_000_000_000_000) millis = Math.trunc(raw / 1_000_000);
  else if (raw >= 100_000_000_000_000) millis = Math.trunc(raw / 1_000);
  else if (raw >= 100_000_000_000) millis = raw;
  else millis = raw * 1_000;
  return millis >= 1_230_768_000_000 && millis <= 253_402_300_799_999 ? millis : null;
}

test("指纹与 Rust 实现逐字节一致", () => {
  // 由 cargo run --example check_parity 产出
  assert.equal(
    messageId(null, "7", 1_723_979_200_000, 42, "hi"),
    "fp:1027e48628b839a29200d13233fe31ff"
  );
});

test("原生 ID 直接内嵌，与 Rust 一致", () => {
  assert.equal(
    messageId("12345", "7", 1_723_979_200_000, 42, "hi"),
    "dm:12345"
  );
});

test("时间分档与 Rust 一致", () => {
  assert.equal(toUnixMillis(1_723_979_200), 1_723_979_200_000);
  assert.equal(toUnixMillis(1_723_979_200_649), 1_723_979_200_649);
  assert.equal(toUnixMillis(1_723_979_200_649_000), 1_723_979_200_649);
  assert.equal(toUnixMillis(1_723_979_200_649_000_000), 1_723_979_200_649);
});

test("非法时间返回 null，与 Rust 一致", () => {
  assert.equal(toUnixMillis(0), null);
  assert.equal(toUnixMillis(-1), null);
  assert.equal(toUnixMillis(12), null);
  assert.equal(toUnixMillis(1_000_000), null);
});

test("指纹对每个分量敏感", () => {
  const base = messageId(null, "7", 1_723_979_200_000, 42, "hi");
  assert.notEqual(base, messageId(null, "8", 1_723_979_200_000, 42, "hi"));
  assert.notEqual(base, messageId(null, "7", 1_723_979_200_001, 42, "hi"));
  assert.notEqual(base, messageId(null, "7", 1_723_979_200_000, 43, "hi"));
  assert.notEqual(base, messageId(null, "7", 1_723_979_200_000, 42, "hi!"));
});

test("JSON 数组序列化避免分隔符歧义", () => {
  assert.notEqual(
    messageId(null, "a", 1_700_000_000_000, 1, "bc"),
    messageId(null, "ab", 1_700_000_000_000, 1, "c")
  );
});
