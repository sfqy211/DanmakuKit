import assert from "node:assert/strict";
import test from "node:test";
import {
  ARCHIVE_TIME_ZONE,
  formatArchiveDateTime,
  formatArchiveDay,
  formatArchiveTime,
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
