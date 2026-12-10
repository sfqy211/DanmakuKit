//! 时间与录制覆盖区间契约。
//!
//! 从 LiveLoom Recorder 的 `capture.rs` 与 LiveLoom Web 的 `src/timeline.rs`
//! 抽出，让两端用同一套时间单位、同一个区间算法。
//!
//! ## 约定
//!
//! - **对外一律 Unix 毫秒**。B 站各命令下发单位不一（秒 / 毫秒 / 微秒 / 纳秒），
//!   用 [`to_unix_millis`] 统一；`DanmakuEvent::timestamp` 是秒，用
//!   [`secs_to_millis`] 转换。
//! - **覆盖区间半开**：`[start_ms, end_ms)`。相邻区间 `[1,5)` 与 `[5,9)` 合并为 `[1,9)`，
//!   不产生缺口。
//! - **缺口 = 观察窗口 − 覆盖并集**。窗口右端是「最后观察时间」，右侧状态未知。

/// 合法 Unix 毫秒时间的下界（2009-01-01）。
pub const MIN_UNIX_MILLIS: i64 = 1_230_768_000_000;
/// 合法 Unix 毫秒时间的上界（9999-12-31）。
pub const MAX_UNIX_MILLIS: i64 = 253_402_300_799_999;

/// 心跳证据的最大间隔：两次心跳超过这个间隔就不再认为期间有连续覆盖。
///
/// B 站弹幕心跳间隔 30 秒，Recorder 允许一次丢失，因此阈值取 65 秒。
pub const EVIDENCE_TIMEOUT_MS: i64 = 65_000;

/// 把可能是秒 / 毫秒 / 微秒 / 纳秒的时间戳统一成 Unix 毫秒。
///
/// 返回 `None` 表示数值不在任何合理区间（例如 0 或纯时长），调用方应丢弃。
pub fn to_unix_millis(raw: i64) -> Option<i64> {
    if raw <= 0 {
        return None;
    }
    let millis = if raw >= 100_000_000_000_000_000 {
        // 纳秒
        raw / 1_000_000
    } else if raw >= 100_000_000_000_000 {
        // 微秒
        raw / 1_000
    } else if raw >= 100_000_000_000 {
        // 毫秒
        raw
    } else {
        // 秒
        raw * 1_000
    };
    (MIN_UNIX_MILLIS..=MAX_UNIX_MILLIS)
        .contains(&millis)
        .then_some(millis)
}

/// Unix 秒 → Unix 毫秒（`DanmakuEvent::timestamp` 用这个）。
pub fn secs_to_millis(secs: i64) -> Option<i64> {
    to_unix_millis(secs)
}

/// 判断一个值是否已经是合法 Unix 毫秒。
pub fn is_valid_unix_millis(value: i64) -> bool {
    (MIN_UNIX_MILLIS..=MAX_UNIX_MILLIS).contains(&value)
}

/// 半开时间区间 `[start_ms, end_ms)`，表示「已确认连续观察到」的时段。
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Interval {
    pub start_ms: i64,
    pub end_ms: i64,
}

impl Interval {
    pub fn new(start_ms: i64, end_ms: i64) -> Self {
        Self { start_ms, end_ms }
    }

    /// 空区间（长度为 0）不参与合并与缺口计算。
    pub fn is_empty(&self) -> bool {
        self.end_ms <= self.start_ms
    }

    pub fn len_ms(&self) -> i64 {
        (self.end_ms - self.start_ms).max(0)
    }
}

/// 合并区间：排序后把重叠或相邻的区间并成一段。
///
/// 输入中的空区间会被丢弃；输出按 `start_ms` 升序且互不重叠。
pub fn merge_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.retain(|interval| !interval.is_empty());
    intervals.sort_unstable_by_key(|item| (item.start_ms, item.end_ms));

    let mut merged: Vec<Interval> = Vec::with_capacity(intervals.len());
    for interval in intervals {
        match merged.last_mut() {
            // 半开区间：start == end 即为相邻，可直接合并
            Some(last) if interval.start_ms <= last.end_ms => {
                last.end_ms = last.end_ms.max(interval.end_ms);
            }
            _ => merged.push(interval),
        }
    }
    merged
}

/// 计算观察窗口内未被覆盖的区间。
///
/// - `start_ms`：场次开始（开播锚点）
/// - `observed_until_ms`：最后观察时间；右侧状态未知，因此窗口是 `[start, observed_until)`
/// - `coverage`：已确认的覆盖区间（内部会先合并）
pub fn gaps_in_window(
    start_ms: i64,
    observed_until_ms: i64,
    coverage: &[Interval],
) -> Vec<Interval> {
    if observed_until_ms <= start_ms {
        return Vec::new();
    }

    let merged = merge_intervals(coverage.to_vec());
    let mut gaps = Vec::new();
    let mut cursor = start_ms;

    for interval in &merged {
        if interval.end_ms <= cursor {
            continue;
        }
        if interval.start_ms >= observed_until_ms {
            break;
        }
        if cursor < interval.start_ms {
            gaps.push(Interval::new(
                cursor,
                interval.start_ms.min(observed_until_ms),
            ));
        }
        cursor = cursor.max(interval.end_ms);
        if cursor >= observed_until_ms {
            break;
        }
    }

    if cursor < observed_until_ms {
        gaps.push(Interval::new(cursor, observed_until_ms));
    }
    gaps
}

/// 覆盖区间总长度（毫秒）。
pub fn covered_millis(coverage: &[Interval]) -> i64 {
    merge_intervals(coverage.to_vec())
        .iter()
        .map(Interval::len_ms)
        .sum()
}

/// 心跳证据累积器。
///
/// Recorder 收到认证回复与每次心跳时调用 [`Self::observe`]；两次证据间隔不超过
/// [`EVIDENCE_TIMEOUT_MS`] 且晚于场次开始时间时，产出一段覆盖区间。
///
/// 与 LiveLoom Recorder 原实现一致：断线时调用 [`Self::reset`] 丢弃上一段证据，
/// 重新连上后从新的认证时刻重新起算，避免把断线期间算成已覆盖。
#[derive(Debug, Clone, Default)]
pub struct CoverageTracker {
    last_evidence_ms: Option<i64>,
    live_start_ms: Option<i64>,
}

impl CoverageTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置场次开播锚点（Unix 毫秒）。早于锚点的证据只从锚点开始计算。
    pub fn set_live_start(&mut self, live_start_ms: Option<i64>) {
        self.live_start_ms = live_start_ms;
    }

    pub fn live_start(&self) -> Option<i64> {
        self.live_start_ms
    }

    /// 记录一次心跳证据，返回新确认的覆盖区间（没有则返回 `None`）。
    pub fn observe(&mut self, at_ms: i64) -> Option<Interval> {
        let previous = self.last_evidence_ms.replace(at_ms)?;
        if at_ms <= previous || at_ms - previous > EVIDENCE_TIMEOUT_MS {
            return None;
        }
        let start_ms = match self.live_start_ms {
            Some(anchor) => previous.max(anchor),
            None => previous,
        };
        (at_ms > start_ms).then(|| Interval::new(start_ms, at_ms))
    }

    /// 断线或切换场次时调用，丢弃尚未成段的证据。
    pub fn reset(&mut self) {
        self.last_evidence_ms = None;
    }

    /// 当前是否持有可用证据（用于判断是否需要重新起算）。
    pub fn has_evidence(&self) -> bool {
        self.last_evidence_ms.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_each_unit() {
        // 2024-08-18 20:26:40 UTC ± 各部分
        assert_eq!(to_unix_millis(1_723_979_200), Some(1_723_979_200_000));
        assert_eq!(to_unix_millis(1_723_979_200_649), Some(1_723_979_200_649));
        assert_eq!(
            to_unix_millis(1_723_979_200_649_000),
            Some(1_723_979_200_649)
        );
        assert_eq!(
            to_unix_millis(1_723_979_200_649_000_000),
            Some(1_723_979_200_649)
        );
    }

    #[test]
    fn rejects_zero_and_out_of_range() {
        assert_eq!(to_unix_millis(0), None);
        assert_eq!(to_unix_millis(-1), None);
        assert_eq!(to_unix_millis(12), None);
        // 微秒量级但结果仍不合法
        assert_eq!(to_unix_millis(1_000_000), None);
    }

    #[test]
    fn secs_to_millis_matches_event_contract() {
        assert_eq!(secs_to_millis(1_723_979_200), Some(1_723_979_200_000));
    }

    #[test]
    fn merges_overlaps_and_adjacent_intervals() {
        let merged = merge_intervals(vec![
            Interval::new(5, 8),
            Interval::new(3, 6),
            Interval::new(10, 12),
            Interval::new(8, 10),
            Interval::new(5, 8),
        ]);
        assert_eq!(merged, vec![Interval::new(3, 12)]);
    }

    #[test]
    fn drops_empty_intervals() {
        let merged = merge_intervals(vec![
            Interval::new(5, 5),
            Interval::new(9, 3),
            Interval::new(1, 2),
        ]);
        assert_eq!(merged, vec![Interval::new(1, 2)]);
    }

    #[test]
    fn computes_gaps_against_window() {
        let coverage = vec![Interval::new(3, 6), Interval::new(8, 10)];
        assert_eq!(
            gaps_in_window(0, 15, &coverage),
            vec![
                Interval::new(0, 3),
                Interval::new(6, 8),
                Interval::new(10, 15)
            ]
        );
        // 完全覆盖
        assert!(gaps_in_window(0, 8, &[Interval::new(0, 8)]).is_empty());
        // 无覆盖
        assert_eq!(gaps_in_window(0, 8, &[]), vec![Interval::new(0, 8)]);
    }

    #[test]
    fn coverage_outside_window_is_clipped() {
        let coverage = vec![Interval::new(-100, 5), Interval::new(7, 100)];
        assert_eq!(gaps_in_window(0, 10, &coverage), vec![Interval::new(5, 7)]);
    }

    #[test]
    fn covered_millis_sums_merged_length() {
        assert_eq!(
            covered_millis(&[
                Interval::new(0, 5),
                Interval::new(3, 8),
                Interval::new(20, 30)
            ]),
            18
        );
    }

    #[test]
    fn tracker_emits_interval_within_timeout() {
        let mut tracker = CoverageTracker::new();
        tracker.set_live_start(Some(1000));
        assert_eq!(tracker.observe(1000), None);
        assert_eq!(tracker.observe(31_000), Some(Interval::new(1000, 31_000)));
        // 第二次从上一证据续上
        assert_eq!(tracker.observe(61_000), Some(Interval::new(31_000, 61_000)));
    }

    #[test]
    fn tracker_drops_evidence_after_timeout() {
        let mut tracker = CoverageTracker::new();
        tracker.observe(1000);
        assert_eq!(tracker.observe(200_000), None);
        // 超时后的那次仍成为新起点
        assert_eq!(
            tracker.observe(231_000),
            Some(Interval::new(200_000, 231_000))
        );
    }

    #[test]
    fn tracker_clamps_to_live_start() {
        let mut tracker = CoverageTracker::new();
        tracker.observe(500);
        tracker.set_live_start(Some(900));
        assert_eq!(tracker.observe(31_500), Some(Interval::new(900, 31_500)));
    }

    #[test]
    fn tracker_reset_clears_evidence() {
        let mut tracker = CoverageTracker::new();
        tracker.observe(1000);
        tracker.reset();
        assert!(!tracker.has_evidence());
        assert_eq!(tracker.observe(31_000), None);
    }
}
