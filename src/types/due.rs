//! 日期 / 日历的纯逻辑：校验、历法与月历。
//!
//! 使用处：日历控件（`features/26`）与 Table 的 Date 单元格。
//!
//! - `"YYYY-MM-DD"` 没有"UTC 午夜还是本地午夜"的歧义，跨时区搬运不会漂成前一天；
//! - **日期比较退化成字符串比较**，服务端因此不需要认识时区，
//!   也不必为一个日期引入 chrono 之类的依赖（长度固定 10 位，字典序 = 时间序）；
//! - 日历运算（星期几 / 月历：加减月、月长、当月网格）在**纯 Rust** 里做，原生 target 可单测；
//!   本机"今天"由画布 `oink-canvas/ui/src/i18n.rs` 取（`js_sys::Date`），不渗进本模块逻辑。
//!
//! 读取一律**宽容**：脏数据里认不出的日期就当"没有日期"，绝不 panic、也不拦截保存
//! （`is_iso_date` 是唯一的判据）。

/// 合法日期的**字符长度**（`YYYY-MM-DD`）。长度固定才有"字典序 = 时间序"这条性质。
pub const DUE_LEN: usize = 10;

/// 严格解析 `YYYY-MM-DD`（4 位年 + `-` + 2 位月 + `-` + 2 位日，且月/日真的存在，含闰年 2 月）。
///
/// **只认 ASCII 数字**（`is_ascii_digit`），全角数字、Unicode 数字一律不认。
pub fn parse_date(s: &str) -> Option<(i64, i64, i64)> {
    let b = s.as_bytes();
    if b.len() != DUE_LEN || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    if !b
        .iter()
        .enumerate()
        .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        return None;
    }
    let num =
        |from: usize, to: usize| -> i64 { b[from..to].iter().fold(0i64, |acc, c| acc * 10 + i64::from(c - b'0')) };
    let (y, m, d) = (num(0, 4), num(5, 7), num(8, 10));
    // 年份 0000 不是个正常日期（`<input type="date">` 的下限也是 0001）
    if y < 1 || !(1..=12).contains(&m) || d < 1 || d > days_in_month(y, m) {
        return None;
    }
    Some((y, m, d))
}

/// `s` 是不是一个合法日期（唯一判据，见模块头）。
pub fn is_iso_date(s: &str) -> bool {
    parse_date(s).is_some()
}

fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(y) => 29,
        2 => 28,
        _ => 0,
    }
}

/// 日期 → **距 1970-01-01 的天数**（Howard Hinnant 的 `days_from_civil`；本仓不引日期库，
/// 这段就是标准算法，逐字可对）。
///
/// `pub` 是为了与服务端共用同一份历法：`oink-core/crates/oink-shared/src/log.rs` 与
/// `oink-core/crates/oink-store/src/data/db.rs` 的 UTC 时间戳（日志与备份文件名）经
/// [`civil_from_days`] 走这条逆变换，**历法实现只有本模块一份**。
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = y - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400; // [0, 399]
    let mp = if m > 2 { m - 3 } else { m + 9 }; // 三月 = 0
    let doy = (153 * mp + 2) / 5 + d - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146097 + doe - 719468
}

/// 天数 → 日期（`civil_from_days`，[`days_from_civil`] 的逆）。
///
/// `pub` 的理由同 [`days_from_civil`]：服务端的 UTC 时间戳（`oink-core/crates/oink-shared/src/log.rs`
/// 的 `stamp_from_unix`、`oink-core/crates/oink-store/src/data/db.rs` 的 `utc_stamp`）委托到这里，
/// **不各自内联一套 floored 除法**，两份拷贝的缺陷不会同步（`AGENTS.md` 约束 18③）。负天数 /
/// 闰年 / 2038 边界由调用侧的单测钉住。
pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    (y + i64::from(m <= 2), m, d)
}

/// `YYYY-MM-DD` 拼装（**无前导零以外的格式自由度**：月/日补零，年份补到 4 位）。
fn fmt_date(y: i64, m: i64, d: i64) -> String {
    format!("{y:04}-{m:02}-{d:02}")
}

/// 星期几：**0 = 周一 … 6 = 周日**（ISO 口径；`WeekStart::iso_days` 也按这套取值）。
pub fn weekday(date: &str) -> Option<i64> {
    let (y, m, d) = parse_date(date)?;
    // 1970-01-01 是周四（z = 0 → 3）
    Some((days_from_civil(y, m, d) + 3).rem_euclid(7))
}

// ── 月历（`features/26` 的日历控件用）─────────────────────────────────────────

/// **周首日**：日历网格的第一列是周日还是周一（控件参数；本仓默认周日，照参考稿）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum WeekStart {
    /// 周日在最左（默认）
    #[default]
    Sunday,
    /// 周一在最左（`weekday()` 的 ISO 口径）
    Monday,
}

impl WeekStart {
    /// 本口径的第一列对应 `weekday()` 的哪个值（0 = 周一 … 6 = 周日）。
    fn first_iso(self) -> i64 {
        match self {
            WeekStart::Sunday => 6,
            WeekStart::Monday => 0,
        }
    }

    /// 一周 7 天的 `weekday()` 值，**按显示顺序**（第一列 → 第七列），星期行取词按它排。
    pub fn iso_days(self) -> [i64; 7] {
        let first = self.first_iso();
        std::array::from_fn(|i| (first + i as i64).rem_euclid(7))
    }
}

/// `YYYY-MM-DD` → `(年, 月)`；非法 → `None`。
pub fn month_of(date: &str) -> Option<(i64, i64)> {
    parse_date(date).map(|(y, m, _)| (y, m))
}

/// `(年, 月)` 加减 `delta` 个月（跨年自然进位，`delta` 可为负）。
pub fn add_months(year: i64, month: i64, delta: i64) -> (i64, i64) {
    let total = year * 12 + (month - 1) + delta;
    (total.div_euclid(12), total.rem_euclid(12) + 1)
}

/// 一个月的日历网格：**7 列**、按 `week_start` 排列，**行数 = 当月用得着的行数（4-6 行）**。
///
/// **末尾那些整行空行不返回**：`features/26` 的「外观」要求面板底部不留白（一个 30 天、周中结束的月
/// 只占 5 行），所以"该画几行"是这里算好的，调用方不必再裁。
/// **本月之外的位置是 `None`**，不显示邻月日期（格子留空）。
/// 返回 `YYYY-MM-DD` 字符串：宿主拿去和自己的值比字符串就够了（同 [`is_iso_date`] 的日期口径）；
/// 月份非法 → 空表。
pub fn month_grid(year: i64, month: i64, week_start: WeekStart) -> Vec<Option<String>> {
    let n = days_in_month(year, month);
    let Some(w) = weekday(&fmt_date(year, month, 1)) else {
        return Vec::new();
    };
    // 1 号落在第几列（`weekday()` 0=周一…6=周日 → 换算到本口径的第一列）
    let col = (w - week_start.first_iso()).rem_euclid(7);
    // 行数 = ceil((前导空格 + 当月天数) / 7)：31 天的月最多 6 行，2 月最少 4 行
    // （手写向上取整：`i64::div_ceil` 在本仓的工具链上还是 unstable）
    let cells = (col + n + 6) / 7 * 7;
    (0..cells)
        .map(|i| {
            let d = i - col + 1;
            (1..=n).contains(&d).then(|| fmt_date(year, month, d))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_date_accepts_only_real_dates() {
        assert!(is_iso_date("2026-09-30"));
        assert!(is_iso_date("2024-02-29"), "闰年 2 月 29 日合法");
        assert!(is_iso_date("0001-01-01"));
        for bad in [
            "2026-2-30",          // 未补零
            "2026-02-30",         // 2 月没有 30 号
            "2023-02-29",         // 平年 2 月 29 日
            "2026-13-01",         // 月越界
            "2026-00-10",         // 月为 0
            "2026-09-00",         // 日为 0
            "2026-09-31",         // 9 月没有 31 号
            "2026/09/30",         // 分隔符
            "2026-09-30 ",        // 尾随空白
            "２０２６-０９-３０", // 全角数字
            "0000-01-01",         // 年份 0
            "",
        ] {
            assert!(!is_iso_date(bad), "不该认：{bad:?}");
        }
    }

    #[test]
    fn weekday_is_iso_monday_zero() {
        // 1970-01-01 = 周四 = 3（0 = 周一）
        assert_eq!(weekday("1970-01-01"), Some(3));
        assert_eq!(weekday("2026-09-28"), Some(0), "2026-09-28 是周一");
        assert_eq!(weekday("2026-10-04"), Some(6), "2026-10-04 是周日");
    }

    #[test]
    fn month_grid_sunday_first_matches_a_real_calendar() {
        // 2026-09-01 是周二（参考稿那张 2026 年 9 月的日历就是这个排法）
        assert_eq!(weekday("2026-09-01"), Some(1), "0 = 周一 → 周二 = 1");
        let g = month_grid(2026, 9, WeekStart::Sunday);
        assert_eq!(g.len(), 35, "9 月要 5 行（30 天 + 2 格前导），尾部整行空行不返回");
        assert_eq!(g[0], None, "周日那格空着");
        assert_eq!(g[1], None, "周一那格空着");
        assert_eq!(g[2].as_deref(), Some("2026-09-01"), "1 号落在周二列");
        assert_eq!(g[6].as_deref(), Some("2026-09-05"), "第一行到周六");
        // 月末：9 月 30 日是周三 → 2 + 29 = 第 31 格（第 5 行第 4 格）
        assert_eq!(g[31].as_deref(), Some("2026-09-30"));
        assert_eq!(g[32], None, "9 月只有 30 天，本行剩下几格空着");
        assert!(g[g.len() - 1].is_none(), "最后一行至少有一个日期，不能整行空");
    }

    #[test]
    fn month_grid_keeps_six_rows_when_the_month_needs_them() {
        // 2026-08-01 是周六、8 月 31 天 → 周首日 = 周日时，前导 6 格 + 31 天 = 37 格 → **6 行**
        assert_eq!(weekday("2026-08-01"), Some(5), "周六");
        let g = month_grid(2026, 8, WeekStart::Sunday);
        assert_eq!(g.len(), 42, "这一档必须给满 6 行");
        assert_eq!(g[6].as_deref(), Some("2026-08-01"), "1 号落在周六列");
        assert_eq!(g[36].as_deref(), Some("2026-08-31"));
        assert!(g[37..].iter().all(Option::is_none), "最后一行只有开头那几格有日期");
    }

    #[test]
    fn month_grid_honours_the_week_start() {
        let sun = month_grid(2026, 9, WeekStart::Sunday);
        let mon = month_grid(2026, 9, WeekStart::Monday);
        assert_eq!(mon[1].as_deref(), Some("2026-09-01"), "周一开头时 1 号在第 2 格");
        assert_eq!(mon[0], None);
        assert_eq!(sun[2].as_deref(), mon[1].as_deref());
        // 两种口径覆盖同一批日期，只是错位一格（行数因此可能差一行：周日开头 5 行、周一开头 5 行）
        let days = |g: &[Option<String>]| g.iter().flatten().count();
        assert_eq!(days(&sun), 30);
        assert_eq!(days(&mon), 30);
    }

    #[test]
    fn month_grid_drops_the_empty_trailing_rows() {
        // 2026-02-01 是周日、2 月 28 天 → 正好 4 行：**不返回第 5、6 行**（面板底部不留白）
        assert_eq!(weekday("2026-02-01"), Some(6), "周日");
        let g = month_grid(2026, 2, WeekStart::Sunday);
        assert_eq!(g.len(), 28, "4 行 × 7");
        assert_eq!(g[0].as_deref(), Some("2026-02-01"));
        assert_eq!(g[27].as_deref(), Some("2026-02-28"));
        // 非法月份 → 空表（调用方什么都不画）
        assert!(month_grid(2026, 13, WeekStart::Sunday).is_empty());
    }

    #[test]
    fn add_months_crosses_years_in_both_directions() {
        assert_eq!(add_months(2026, 9, 0), (2026, 9));
        assert_eq!(add_months(2026, 12, 1), (2027, 1));
        assert_eq!(add_months(2026, 1, -1), (2025, 12));
        assert_eq!(add_months(2026, 1, -13), (2024, 12));
        assert_eq!(add_months(2026, 11, 14), (2028, 1));
    }

    #[test]
    fn month_of_and_days_in_month_are_strict() {
        assert_eq!(month_of("2026-09-30"), Some((2026, 9)));
        assert_eq!(month_of("2026-09-31"), None, "9 月没有 31 号");
        assert_eq!(month_of("nope"), None);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2024, 2), 29, "闰年");
        assert_eq!(days_in_month(1900, 2), 28, "整百不闰");
        assert_eq!(days_in_month(2000, 2), 29, "四百年又闰");
        assert_eq!(days_in_month(2026, 4), 30);
    }
}
