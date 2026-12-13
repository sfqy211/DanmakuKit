/** 归档场景固定使用的时区：B 站直播按北京时间归档，与观众本地时区无关。 */
export const ARCHIVE_TIME_ZONE = "Asia/Shanghai";

const CLOCK_FORMATTERS = new Map<string, Intl.DateTimeFormat>();
const DAY_FORMATTERS = new Map<string, Intl.DateTimeFormat>();

const CLOCK_OPTIONS: Intl.DateTimeFormatOptions = {
  hourCycle: "h23",
  hour: "2-digit",
  minute: "2-digit",
  second: "2-digit",
};

const DAY_OPTIONS: Intl.DateTimeFormatOptions = {
  year: "numeric",
  month: "2-digit",
  day: "2-digit",
};

/**
 * 按 timeZone 取缓存的 formatter：每帧都 new Intl.DateTimeFormat 很贵，而时区在
 * 一次渲染里通常相同。非法时区串回退到归档时区，避免一条坏数据让整行抛错。
 */
function resolveFormatter(
  cache: Map<string, Intl.DateTimeFormat>,
  timeZone: string,
  locale: string,
  options: Intl.DateTimeFormatOptions,
): Intl.DateTimeFormat {
  const cached = cache.get(timeZone);
  if (cached) return cached;

  let formatter: Intl.DateTimeFormat;
  try {
    formatter = new Intl.DateTimeFormat(locale, { ...options, timeZone });
  } catch {
    formatter = new Intl.DateTimeFormat(locale, {
      ...options,
      timeZone: ARCHIVE_TIME_ZONE,
    });
  }
  cache.set(timeZone, formatter);
  return formatter;
}

function pickPart(parts: Intl.DateTimeFormatPart[], type: string): string {
  return parts.find((part) => part.type === type)?.value ?? "";
}

function clockInTimeZone(date: Date, timeZone: string): string {
  const parts = resolveFormatter(CLOCK_FORMATTERS, timeZone, "en-GB", CLOCK_OPTIONS).formatToParts(date);
  return `${pickPart(parts, "hour")}:${pickPart(parts, "minute")}:${pickPart(parts, "second")}`;
}

function dayInTimeZone(date: Date, timeZone: string): string {
  const parts = resolveFormatter(DAY_FORMATTERS, timeZone, "sv-SE", DAY_OPTIONS).formatToParts(date);
  return `${pickPart(parts, "year")}-${pickPart(parts, "month")}-${pickPart(parts, "day")}`;
}

/**
 * unix 秒时间戳 → 时刻 HH:MM（withSeconds 时到 HH:MM:SS），空值返回空串。
 *
 * 缺省仍按浏览器本地时区，保持既有消费方的行为；归档场景显式传
 * `ARCHIVE_TIME_ZONE`（或任意 IANA 时区）即可固定口径。非法时区回退到归档时区。
 */
export function formatTimestamp(
  ts?: number,
  withSeconds = false,
  timeZone?: string,
): string {
  if (!ts) return "";
  const date = new Date(ts * 1000);
  if (timeZone === undefined) {
    const pad = (value: number) => String(value).padStart(2, "0");
    const clock = `${pad(date.getHours())}:${pad(date.getMinutes())}`;
    return withSeconds ? `${clock}:${pad(date.getSeconds())}` : clock;
  }

  const clock = clockInTimeZone(date, timeZone);
  return withSeconds ? clock : clock.slice(0, 5);
}

/**
 * unix 秒时间戳 → 完整时间 YYYY-MM-DD HH:MM:SS（右键菜单里展示用），空值返回空串。
 *
 * 时区语义与 {@link formatTimestamp} 相同：缺省跟随浏览器本地时区，显式传入时固定该时区。
 */
export function formatDateTime(ts?: number, timeZone?: string): string {
  if (!ts) return "";
  const date = new Date(ts * 1000);
  if (timeZone === undefined) {
    const pad = (value: number) => String(value).padStart(2, "0");
    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${formatTimestamp(ts, true)}`;
  }

  return `${dayInTimeZone(date, timeZone)} ${clockInTimeZone(date, timeZone)}`;
}

const ARCHIVE_DAY_FORMAT = new Intl.DateTimeFormat("sv-SE", {
  timeZone: ARCHIVE_TIME_ZONE,
  year: "numeric",
  month: "2-digit",
  day: "2-digit",
});

const ARCHIVE_CLOCK_FORMAT = new Intl.DateTimeFormat("zh-CN", {
  timeZone: ARCHIVE_TIME_ZONE,
  hourCycle: "h23",
  hour: "2-digit",
  minute: "2-digit",
  second: "2-digit",
});

/**
 * Unix **毫秒** → 上海时区日期 `YYYY-MM-DD`。
 *
 * 归档按开播日期分组，必须固定时区：观众在东京还是洛杉矶都应看到同一天，
 * 否则同一场直播会落到不同日期下。
 */
export function formatArchiveDay(ms: number): string {
  return ARCHIVE_DAY_FORMAT.format(new Date(ms));
}

/** Unix **毫秒** → 上海时区时刻 `HH:MM:SS`。 */
export function formatArchiveTime(ms: number, withSeconds = true): string {
  const text = ARCHIVE_CLOCK_FORMAT.format(new Date(ms));
  return withSeconds ? text : text.slice(0, 5);
}

/** Unix **毫秒** → 上海时区完整时间 `YYYY-MM-DD HH:MM:SS`。 */
export function formatArchiveDateTime(ms: number): string {
  return `${formatArchiveDay(ms)} ${formatArchiveTime(ms)}`;
}

/**
 * 解析 B 站弹幕气泡配色：`#AARRGGBB,#AARRGGBB,#AARRGGBB`（起始 / 结束 / 边框）。
 *
 * 注意是 **Android 的 AARRGGBB**，不是 Web 的 RRGGBBAA——B 站的下发值如
 * `#1453BAFF` 拆成 A=0x14(8%) R=0x53 G=0xBA B=0xFF，即 8% 不透明的浅蓝；
 * 若按 Web 顺序读会得到「完全不透明的深蓝」，颜色和观感全错。
 * 同一用户的三段色常用同一个 RGB、只递增 Alpha，正是渐变起止的正确形态。
 *
 * 段数不足时退化为纯色；任一颜色非法则整条作废（返回 undefined），
 * 避免把半截颜色塞进 CSS 导致整条弹幕背景变成透明或黑色。
 */
export function parseBubbleColor(
  raw?: string,
): { start: string; end: string; border?: string } | undefined {
  if (!raw) return undefined;
  const parts = raw
    .split(",")
    .map((part) => part.trim())
    .filter(Boolean);
  if (parts.length === 0) return undefined;

  // AARRGGBB 需要 8 位；6 位按普通 RRGGBB 原样透传（不带 alpha）
  const toCss = (value: string): string | undefined => {
    const hex = value.replace(/^#/, "");
    if (/^[\da-f]{8}$/i.test(hex)) {
      // AARRGGBB -> #RRGGBBAA（CSS 顺序）
      return `#${hex.slice(2)}${hex.slice(0, 2)}`.toLowerCase();
    }
    if (/^[\da-f]{6}$/i.test(hex)) return `#${hex.toLowerCase()}`;
    return undefined;
  };

  const converted = parts.map(toCss);
  if (converted.some((value) => value === undefined)) return undefined;

  const [start, end, border] = converted as string[];
  return { start, end: end ?? start, border };
}
