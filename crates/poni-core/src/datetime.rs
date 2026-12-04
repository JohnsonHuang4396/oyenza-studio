//! Calendar helpers. The Windows layer supplies the local wall-clock time
//! (`GetLocalTime`); everything here is pure arithmetic.

use crate::i18n::Locale;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalDateTime {
    pub year: i32,
    pub month: u8, // 1..=12
    pub day: u8,   // 1..=31
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl LocalDateTime {
    /// 0 = Sunday … 6 = Saturday.
    pub fn weekday(&self) -> u8 {
        weekday_from_days(days_from_civil(self.year, self.month, self.day))
    }
    /// `YYYY-MM-DD`, used as the key for daily logs.
    pub fn day_key(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
    /// Minutes since local midnight.
    pub fn minute_of_day(&self) -> u32 {
        self.hour as u32 * 60 + self.minute as u32
    }
    /// The same wall-clock day shifted by `delta` days.
    pub fn add_days(&self, delta: i64) -> LocalDateTime {
        let (y, m, d) = civil_from_days(days_from_civil(self.year, self.month, self.day) + delta);
        LocalDateTime { year: y, month: m, day: d, ..*self }
    }
}

/// Days since 1970-01-01 for a proleptic Gregorian date (H. Hinnant's algorithm).
pub fn days_from_civil(y: i32, m: u8, d: u8) -> i64 {
    let y = if m <= 2 { y as i64 - 1 } else { y as i64 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = m as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn civil_from_days(z: i64) -> (i32, u8, u8) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u8;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
    ((if m <= 2 { y + 1 } else { y }) as i32, m, d)
}

/// Fixed UTC+8 offset in seconds for Beijing Time (China Standard Time).
pub const BEIJING_UTC_OFFSET_SECS: i64 = 8 * 3600;

/// Wall-clock date and time for a Unix timestamp at a fixed UTC offset in seconds.
pub fn utc_offset_at(unix: i64, offset_secs: i64) -> LocalDateTime {
    let shifted = unix + offset_secs;
    let days = shifted.div_euclid(86_400);
    let secs_in_day = shifted.rem_euclid(86_400) as u32;
    let (year, month, day) = civil_from_days(days);
    LocalDateTime {
        year,
        month,
        day,
        hour: (secs_in_day / 3600) as u8,
        minute: ((secs_in_day % 3600) / 60) as u8,
        second: (secs_in_day % 60) as u8,
    }
}

/// Wall-clock date and time in Beijing Time (UTC+8) for a Unix timestamp.
pub fn beijing_at(unix: i64) -> LocalDateTime {
    utc_offset_at(unix, BEIJING_UTC_OFFSET_SECS)
}

/// 0 = Sunday.
pub fn weekday_from_days(z: i64) -> u8 {
    (if z >= -4 { (z + 4) % 7 } else { (z + 5) % 7 + 6 }) as u8
}

pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
    }
}

pub const WEEKDAY_SHORT: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
pub const WEEKDAY_SHORT_ZH: [&str; 7] = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];
pub const WEEKDAY_LONG: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
pub const WEEKDAY_LONG_ZH: [&str; 7] = ["星期日", "星期一", "星期二", "星期三", "星期四", "星期五", "星期六"];
pub const WEEKDAY_INITIALS_EN: [&str; 7] = ["M", "T", "W", "T", "F", "S", "S"];
pub const WEEKDAY_INITIALS_ZH: [&str; 7] = ["一", "二", "三", "四", "五", "六", "日"];
pub const MONTH_SHORT: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
pub const MONTH_LONG: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
pub const MONTH_ZH: [&str; 12] = ["1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月"];

pub fn weekday_short(weekday: u8, locale: Locale) -> &'static str {
    let idx = (weekday as usize) % 7;
    match locale {
        Locale::En => WEEKDAY_SHORT[idx],
        Locale::ZhCn => WEEKDAY_SHORT_ZH[idx],
    }
}

pub fn weekday_long(weekday: u8, locale: Locale) -> &'static str {
    let idx = (weekday as usize) % 7;
    match locale {
        Locale::En => WEEKDAY_LONG[idx],
        Locale::ZhCn => WEEKDAY_LONG_ZH[idx],
    }
}

/// Monday-first single-glyph weekday headers for calendar grids.
pub fn weekday_initials(locale: Locale) -> [&'static str; 7] {
    match locale {
        Locale::En => WEEKDAY_INITIALS_EN,
        Locale::ZhCn => WEEKDAY_INITIALS_ZH,
    }
}

pub fn month_short(month: u8, locale: Locale) -> &'static str {
    let idx = (month.clamp(1, 12) - 1) as usize;
    match locale {
        Locale::En => MONTH_SHORT[idx],
        Locale::ZhCn => MONTH_ZH[idx],
    }
}

pub fn month_long(month: u8, locale: Locale) -> &'static str {
    let idx = (month.clamp(1, 12) - 1) as usize;
    match locale {
        Locale::En => MONTH_LONG[idx],
        Locale::ZhCn => MONTH_ZH[idx],
    }
}

/// "Sat 24 Oct"
pub fn fmt_date_short(t: &LocalDateTime) -> String {
    format!(
        "{} {} {}",
        WEEKDAY_SHORT[t.weekday() as usize],
        t.day,
        MONTH_SHORT[(t.month.clamp(1, 12) - 1) as usize]
    )
}

/// Localized short date: `"Thu, Dec 3"` (En) / `"12月3日 周四"` (ZhCn).
pub fn fmt_date_short_for(t: &LocalDateTime, locale: Locale) -> String {
    match locale {
        Locale::En => format!("{}, {} {}", weekday_short(t.weekday(), Locale::En), month_short(t.month, Locale::En), t.day),
        Locale::ZhCn => format!("{}月{}日 {}", t.month.clamp(1, 12), t.day, weekday_short(t.weekday(), Locale::ZhCn)),
    }
}

/// Localized year & month: `"December 2026"` (En) / `"2026年12月"` (ZhCn).
pub fn fmt_year_month(year: i32, month: u8, locale: Locale) -> String {
    match locale {
        Locale::En => format!("{} {}", month_long(month, Locale::En), year),
        Locale::ZhCn => format!("{}年{}月", year, month.clamp(1, 12)),
    }
}

/// Localized day & full month: `"24 October"` (En) / `"10月24日"` (ZhCn).
pub fn fmt_month_day(month: u8, day: u8, locale: Locale) -> String {
    match locale {
        Locale::En => format!("{} {}", day, month_long(month, Locale::En)),
        Locale::ZhCn => format!("{}月{}日", month.clamp(1, 12), day),
    }
}

/// Localized day & short month: `"24 Sep"` (En) / `"9月24日"` (ZhCn).
pub fn fmt_month_day_short(month: u8, day: u8, locale: Locale) -> String {
    match locale {
        Locale::En => format!("{} {}", day, month_short(month, Locale::En)),
        Locale::ZhCn => format!("{}月{}日", month.clamp(1, 12), day),
    }
}

/// Format a date/time using a custom token pattern.
///
/// Supported tokens (longest match first, case-sensitive):
/// - `YYYY` (4-digit year), `YY` (2-digit year)
/// - `MM` (01-12), `M` (1-12)
/// - `DD` (01-31), `D` (1-31)
/// - `HH` (00-23), `H` (0-23)
/// - `hh` (01-12), `h` (1-12)
/// - `mm` (00-59), `m` (0-59)
/// - `ss` (00-59), `s` (0-59)
/// - `A` (`AM`/`PM`), `a` (`am`/`pm`)
///
/// Any other characters (slashes, colons, spaces, Chinese characters, etc.) are copied verbatim.
pub fn fmt_custom_clock(t: &LocalDateTime, pattern: &str) -> String {
    let mut out = String::with_capacity(pattern.len() + 8);
    let mut rest = pattern;
    let h12 = match t.hour % 12 {
        0 => 12,
        h => h,
    };
    let is_pm = t.hour >= 12;
    while !rest.is_empty() {
        if let Some(next) = rest.strip_prefix("YYYY") {
            out.push_str(&format!("{:04}", t.year));
            rest = next;
        } else if let Some(next) = rest.strip_prefix("YY") {
            out.push_str(&format!("{:02}", t.year.rem_euclid(100)));
            rest = next;
        } else if let Some(next) = rest.strip_prefix("MM") {
            out.push_str(&format!("{:02}", t.month));
            rest = next;
        } else if let Some(next) = rest.strip_prefix("DD") {
            out.push_str(&format!("{:02}", t.day));
            rest = next;
        } else if let Some(next) = rest.strip_prefix("HH") {
            out.push_str(&format!("{:02}", t.hour));
            rest = next;
        } else if let Some(next) = rest.strip_prefix("hh") {
            out.push_str(&format!("{:02}", h12));
            rest = next;
        } else if let Some(next) = rest.strip_prefix("mm") {
            out.push_str(&format!("{:02}", t.minute));
            rest = next;
        } else if let Some(next) = rest.strip_prefix("ss") {
            out.push_str(&format!("{:02}", t.second));
            rest = next;
        } else if let Some(next) = rest.strip_prefix('M') {
            out.push_str(&t.month.to_string());
            rest = next;
        } else if let Some(next) = rest.strip_prefix('D') {
            out.push_str(&t.day.to_string());
            rest = next;
        } else if let Some(next) = rest.strip_prefix('H') {
            out.push_str(&t.hour.to_string());
            rest = next;
        } else if let Some(next) = rest.strip_prefix('h') {
            out.push_str(&h12.to_string());
            rest = next;
        } else if let Some(next) = rest.strip_prefix('m') {
            out.push_str(&t.minute.to_string());
            rest = next;
        } else if let Some(next) = rest.strip_prefix('s') {
            out.push_str(&t.second.to_string());
            rest = next;
        } else if let Some(next) = rest.strip_prefix('A') {
            out.push_str(if is_pm { "PM" } else { "AM" });
            rest = next;
        } else if let Some(next) = rest.strip_prefix('a') {
            out.push_str(if is_pm { "pm" } else { "am" });
            rest = next;
        } else {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
    }
    out
}

/// Whether a custom clock pattern contains a seconds token (`ss` or `s`).
pub fn clock_pattern_has_seconds(pattern: &str) -> bool {
    let mut rest = pattern;
    while !rest.is_empty() {
        if let Some(next) = rest.strip_prefix("YYYY")
            .or_else(|| rest.strip_prefix("YY"))
            .or_else(|| rest.strip_prefix("MM"))
            .or_else(|| rest.strip_prefix("DD"))
            .or_else(|| rest.strip_prefix("HH"))
            .or_else(|| rest.strip_prefix("hh"))
            .or_else(|| rest.strip_prefix("mm"))
        {
            rest = next;
        } else if rest.starts_with("ss") || rest.starts_with('s') {
            return true;
        } else {
            let ch = rest.chars().next().unwrap();
            rest = &rest[ch.len_utf8()..];
        }
    }
    false
}

/// Whether a custom clock pattern already includes date tokens (`YYYY`/`YY`/`MM`/`M`/`DD`/`D`).
pub fn clock_pattern_has_date(pattern: &str) -> bool {
    let mut rest = pattern;
    while !rest.is_empty() {
        if rest.starts_with("YYYY")
            || rest.starts_with("YY")
            || rest.starts_with("MM")
            || rest.starts_with("DD")
            || rest.starts_with('M')
            || rest.starts_with('D')
        {
            return true;
        }
        let ch = rest.chars().next().unwrap();
        rest = &rest[ch.len_utf8()..];
    }
    false
}

/// "19:05" or "7:05 PM"
pub fn fmt_clock(t: &LocalDateTime, use_24h: bool) -> String {
    if use_24h {
        format!("{:02}:{:02}", t.hour, t.minute)
    } else {
        let h = match t.hour % 12 {
            0 => 12,
            h => h,
        };
        format!("{}:{:02} {}", h, t.minute, if t.hour < 12 { "AM" } else { "PM" })
    }
}

/// "3:07", "1:02:03" (negative values clamp to 0).
pub fn fmt_duration(secs: f64) -> String {
    let s = secs.max(0.0).floor() as u64;
    let (h, m, s) = (s / 3600, (s / 60) % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// Countdown "24:59" — rounds up so a timer shows 25:00 at start and 0:00 only at the end.
pub fn fmt_countdown(secs: f64) -> String {
    let s = secs.max(0.0).ceil() as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}

/// The five-week calendar grid on Today: 35 days starting from this week's Monday.
pub const GRID_DAYS: i64 = 35;

/// The grid's first date: the Monday of `today`'s week (days since 1970-01-01).
pub fn grid_start(today: i64) -> i64 {
    today - (i64::from(weekday_from_days(today)) + 6) % 7
}

/// "YYYY-MM-DD" (or "YYYY-MM-DD HH:MM") as days since 1970-01-01.
pub fn day_num(s: &str) -> Option<i64> {
    let mut it = s.get(..10)?.split('-');
    let y: i32 = it.next()?.parse().ok()?;
    let m: u8 = it.next()?.parse().ok()?;
    let d: u8 = it.next()?.parse().ok()?;
    ((1..=12).contains(&m) && (1..=31).contains(&d) && (s.len() == 10 || s.as_bytes().get(10) == Some(&b' ')))
        .then(|| days_from_civil(y, m, d))
}

/// Month grid with weeks starting on Monday: 6 rows × 7 columns of day
/// numbers (`None` outside the month).
pub fn month_grid(year: i32, month: u8) -> [[Option<u8>; 7]; 6] {
    let mut grid = [[None; 7]; 6];
    let first_wd = weekday_from_days(days_from_civil(year, month, 1)); // 0 = Sun
    let offset = (first_wd as usize + 6) % 7; // Monday-first column
    let n = days_in_month(year, month) as usize;
    for day in 1..=n {
        let cell = offset + day - 1;
        grid[cell / 7][cell % 7] = Some(day as u8);
    }
    grid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_roundtrip() {
        for z in [-800_000i64, -1, 0, 1, 19_000, 20_385, 2_000_000] {
            let (y, m, d) = civil_from_days(z);
            assert_eq!(days_from_civil(y, m, d), z);
        }
    }

    #[test]
    fn known_weekday() {
        // 24 Oct 2026 is a Saturday.
        let t = LocalDateTime { year: 2026, month: 10, day: 24, ..Default::default() };
        assert_eq!(t.weekday(), 6);
        assert_eq!(fmt_date_short(&t), "Sat 24 Oct");
        // 1 Jan 1970 was a Thursday.
        assert_eq!(weekday_from_days(0), 4);
    }

    #[test]
    fn add_days_crosses_months_and_leap_years() {
        let t = LocalDateTime { year: 2028, month: 2, day: 28, ..Default::default() };
        assert_eq!(t.add_days(1).day_key(), "2028-02-29");
        assert_eq!(t.add_days(2).day_key(), "2028-03-01");
        assert_eq!(t.add_days(-59).day_key(), "2027-12-31");
    }

    #[test]
    fn formats() {
        let t = LocalDateTime { year: 2026, month: 10, day: 24, hour: 19, minute: 5, second: 0 };
        assert_eq!(fmt_clock(&t, true), "19:05");
        assert_eq!(fmt_clock(&t, false), "7:05 PM");
        assert_eq!(fmt_duration(187.9), "3:07");
        assert_eq!(fmt_duration(3723.0), "1:02:03");
        assert_eq!(fmt_countdown(1500.0), "25:00");
        assert_eq!(fmt_countdown(1499.2), "25:00");
        assert_eq!(fmt_countdown(0.0), "00:00");
    }

    #[test]
    fn grid_layout() {
        // October 2026 starts on a Thursday → Monday-first column 3.
        let g = month_grid(2026, 10);
        assert_eq!(g[0][3], Some(1));
        assert_eq!(g[0][2], None);
        let last = g.iter().flatten().filter_map(|d| *d).max().unwrap();
        assert_eq!(last, 31);
    }

    #[test]
    fn five_week_grid_starts_on_monday_of_todays_week() {
        assert_eq!(GRID_DAYS, 35);
        // 2026-10-26 is Monday -> starts on itself.
        let mon = days_from_civil(2026, 10, 26);
        assert_eq!(grid_start(mon), mon);
        // 2026-10-28 is Wednesday -> starts on Monday 2026-10-26.
        let wed = days_from_civil(2026, 10, 28);
        assert_eq!(grid_start(wed), mon);
        // 2026-11-01 is Sunday -> starts on Monday 2026-10-26.
        let sun = days_from_civil(2026, 11, 1);
        assert_eq!(grid_start(sun), mon);
        // day_num parses YYYY-MM-DD and rejects invalid dates.
        assert_eq!(day_num("2026-10-26"), Some(mon));
        assert_eq!(day_num("2026-13-01"), None);
        assert_eq!(day_num("bad"), None);
    }

    #[test]
    fn bilingual_date_weekday_and_month_formats() {
        // 2026-12-03 is a Thursday.
        let t = LocalDateTime { year: 2026, month: 12, day: 3, hour: 9, minute: 30, second: 0 };
        assert_eq!(t.weekday(), 4);
        assert_eq!(fmt_date_short_for(&t, Locale::En), "Thu, Dec 3");
        assert_eq!(fmt_date_short_for(&t, Locale::ZhCn), "12月3日 周四");
        assert_eq!(fmt_year_month(2026, 12, Locale::En), "December 2026");
        assert_eq!(fmt_year_month(2026, 12, Locale::ZhCn), "2026年12月");
        assert_eq!(fmt_month_day(12, 3, Locale::En), "3 December");
        assert_eq!(fmt_month_day(12, 3, Locale::ZhCn), "12月3日");
        assert_eq!(fmt_month_day_short(9, 24, Locale::En), "24 Sep");
        assert_eq!(fmt_month_day_short(9, 24, Locale::ZhCn), "9月24日");
        assert_eq!(weekday_short(4, Locale::En), "Thu");
        assert_eq!(weekday_short(4, Locale::ZhCn), "周四");
        assert_eq!(weekday_long(4, Locale::En), "Thursday");
        assert_eq!(weekday_long(4, Locale::ZhCn), "星期四");
        assert_eq!(weekday_initials(Locale::En), ["M", "T", "W", "T", "F", "S", "S"]);
        assert_eq!(weekday_initials(Locale::ZhCn), ["一", "二", "三", "四", "五", "六", "日"]);
        assert_eq!(month_short(12, Locale::En), "Dec");
        assert_eq!(month_short(12, Locale::ZhCn), "12月");
        assert_eq!(month_long(12, Locale::En), "December");
        assert_eq!(month_long(12, Locale::ZhCn), "12月");
    }

    #[test]
    fn beijing_time_converts_unix_timestamp_across_day_and_year_boundaries() {
        // 1970-01-01 00:00:00 UTC -> 1970-01-01 08:00:00 CST (UTC+8).
        assert_eq!(
            beijing_at(0),
            LocalDateTime { year: 1970, month: 1, day: 1, hour: 8, minute: 0, second: 0 }
        );
        // 2026-12-31 18:30:45 UTC -> 2027-01-01 02:30:45 CST (crosses day & year).
        let dec31_utc = days_from_civil(2026, 12, 31) * 86_400 + 18 * 3600 + 30 * 60 + 45;
        assert_eq!(
            beijing_at(dec31_utc),
            LocalDateTime { year: 2027, month: 1, day: 1, hour: 2, minute: 30, second: 45 }
        );
        // 2024-02-28 20:05:00 UTC -> 2024-02-29 04:05:00 CST (leap day).
        let leap_utc = days_from_civil(2024, 2, 28) * 86_400 + 20 * 3600 + 5 * 60;
        assert_eq!(
            beijing_at(leap_utc),
            LocalDateTime { year: 2024, month: 2, day: 29, hour: 4, minute: 5, second: 0 }
        );
    }

    #[test]
    fn custom_clock_format_supports_ymd_hms_and_detects_seconds_and_date() {
        let t = LocalDateTime { year: 2026, month: 4, day: 7, hour: 19, minute: 5, second: 9 };
        assert_eq!(fmt_custom_clock(&t, "YYYY/MM/DD HH:mm:ss"), "2026/04/07 19:05:09");
        assert_eq!(fmt_custom_clock(&t, "MM/DD HH:mm"), "04/07 19:05");
        assert_eq!(fmt_custom_clock(&t, "YY-M-D h:m:s A"), "26-4-7 7:5:9 PM");
        assert_eq!(fmt_custom_clock(&t, "北京 HH:mm:ss"), "北京 19:05:09");
        assert_eq!(fmt_custom_clock(&t, "HH:mm"), "19:05");

        assert!(clock_pattern_has_seconds("YYYY/MM/DD HH:mm:ss"));
        assert!(clock_pattern_has_seconds("HH:mm:s"));
        assert!(!clock_pattern_has_seconds("MM/DD HH:mm"));
        assert!(!clock_pattern_has_seconds("HH:mm"));

        assert!(clock_pattern_has_date("YYYY/MM/DD HH:mm:ss"));
        assert!(clock_pattern_has_date("MM/DD HH:mm"));
        assert!(!clock_pattern_has_date("HH:mm:ss"));
    }
}
