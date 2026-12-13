import assert from "node:assert/strict";
import test from "node:test";
import {
  ARCHIVE_TIME_ZONE,
  formatArchiveDateTime,
  formatArchiveDay,
  formatArchiveTime,
  formatDateTime,
  formatTimestamp,
} from "../dist/display.js";

// 2024-08-18T11:06:40Z = 上海 2024-08-18 19:06:40
const SAMPLE_MS = 1_723_979_200_000;

test("归档日期固定使用上海时区", () => {
  assert.equal(ARCHIVE_TIME_ZONE, "Asia/Shanghai");
  assert.equal(formatArchiveDay(SAMPLE_MS), "2024-08-18");
});

test("时刻按上海时区显示", () => {
  assert.equal(formatArchiveTime(SAMPLE_MS), "19:06:40");
  assert.equal(formatArchiveTime(SAMPLE_MS, false), "19:06");
});

test("完整时间拼接日期与时刻", () => {
  assert.equal(formatArchiveDateTime(SAMPLE_MS), "2024-08-18 19:06:40");
});

test("跨零点的 UTC 时间落到上海的下一天", () => {
  // 2024-08-18T16:30:00Z = 上海 2024-08-19 00:30:00
  const ms = Date.UTC(2024, 7, 18, 16, 30, 0);
  assert.equal(formatArchiveDay(ms), "2024-08-19");
  assert.equal(formatArchiveTime(ms), "00:30:00");
});

test("跨年边界的日期分组", () => {
  // 2024-12-31T16:00:00Z = 上海 2025-01-01 00:00:00
  const ms = Date.UTC(2024, 11, 31, 16, 0, 0);
  assert.equal(formatArchiveDay(ms), "2025-01-01");
});

test("结果不受运行环境时区影响", () => {
  // 若实现误用本地时区，在非 +08:00 的机器上会得到不同日期
  const offset = new Date(SAMPLE_MS).getTimezoneOffset();
  assert.equal(formatArchiveDay(SAMPLE_MS), "2024-08-18", `本机时区偏移 ${offset}`);
  assert.equal(formatArchiveTime(SAMPLE_MS), "19:06:40");
});

// 1_723_979_200 秒 = 2024-08-18T11:06:40Z
const SAMPLE_SECONDS = SAMPLE_MS / 1000;

test("formatTimestamp 的时区参数缺省仍按浏览器本地时区", () => {
  // 既有桌面端调用方不带第三个参数，默认行为不能变
  const local = new Date(SAMPLE_MS);
  const pad = (value) => String(value).padStart(2, "0");
  assert.equal(
    formatTimestamp(SAMPLE_SECONDS, true),
    `${pad(local.getHours())}:${pad(local.getMinutes())}:${pad(local.getSeconds())}`,
  );
  assert.equal(
    formatDateTime(SAMPLE_SECONDS),
    `${local.getFullYear()}-${pad(local.getMonth() + 1)}-${pad(local.getDate())} ${formatTimestamp(SAMPLE_SECONDS, true)}`,
  );
});

test("显式传入时区时固定该时区输出", () => {
  assert.equal(formatTimestamp(SAMPLE_SECONDS, true, ARCHIVE_TIME_ZONE), "19:06:40");
  assert.equal(formatTimestamp(SAMPLE_SECONDS, false, ARCHIVE_TIME_ZONE), "19:06");
  assert.equal(formatDateTime(SAMPLE_SECONDS, ARCHIVE_TIME_ZONE), "2024-08-18 19:06:40");

  assert.equal(formatTimestamp(SAMPLE_SECONDS, true, "UTC"), "11:06:40");
  assert.equal(formatDateTime(SAMPLE_SECONDS, "UTC"), "2024-08-18 11:06:40");

  // 8 月纽约是 EDT（UTC-4），不是标准时间的 -5
  assert.equal(formatTimestamp(SAMPLE_SECONDS, true, "America/New_York"), "07:06:40");
  assert.equal(formatDateTime(SAMPLE_SECONDS, "America/New_York"), "2024-08-18 07:06:40");
});

test("时区参数跨零点时日期与时刻一起换算", () => {
  // 2024-08-18T16:30:00Z = 上海 00:30，UTC 仍是前一天 16:30
  const seconds = Date.UTC(2024, 7, 18, 16, 30, 0) / 1000;
  assert.equal(formatDateTime(seconds, ARCHIVE_TIME_ZONE), "2024-08-19 00:30:00");
  assert.equal(formatDateTime(seconds, "UTC"), "2024-08-18 16:30:00");
});

test("非法时区回退到归档时区而不是抛错", () => {
  assert.equal(formatTimestamp(SAMPLE_SECONDS, true, "Not/AZone"), "19:06:40");
  assert.equal(formatDateTime(SAMPLE_SECONDS, "Not/AZone"), "2024-08-18 19:06:40");
  assert.equal(formatTimestamp(undefined, true, "Not/AZone"), "");
  assert.equal(formatDateTime(0, "Not/AZone"), "");
});
