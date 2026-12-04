//! Today page: local date, five-week calendar grid, and system status tiles.
//!
//! On the left the current weekday, date, and five weeks starting from this
//! Monday; on the right four local stat tiles (CPU, memory, disk, battery or
//! uptime). On an island narrower than [`COMPACT_BELOW`] the weeks make way
//! for the tiles. The header leaves the date out on this page, so the page
//! always shows it.
//!
//! Stats are sampled once a second by the app while this page is open.

use crate::commands::Command;
use crate::gfx::{TextStyle, Weight};
use crate::icons::Icon;
use crate::state::{AppState, PowerState, SysStats};
use crate::ui::{wid_n, Ui};
use poni_core::datetime::{
    civil_from_days, days_from_civil, fmt_clock, fmt_month_day, fmt_month_day_short, grid_start, weekday_from_days, weekday_initials, weekday_long,
    weekday_short, LocalDateTime, GRID_DAYS,
};
use poni_core::geom::{palette, Color, Point, Rect};
use poni_core::i18n::{tr, Locale};
use poni_core::sysmon::Module;

const HEIGHT: f32 = 200.0;

/// Below this content width the weeks make way for the tiles (the island can
/// be made as narrow as 480).
const COMPACT_BELOW: f32 = 480.0;
const CELL_W: f32 = 23.0;
const GRID_W: f32 = 7.0 * CELL_W;
/// A week's row.
const CELL_H: f32 = 26.0;
/// The initials row, under the weekday and the date.
const GRID_Y: f32 = 48.0;
const INITIALS_H: f32 = 16.0;
const COL_GAP: f32 = 20.0;
const TILE_GAP: f32 = 8.0;
const TILE_RADIUS: f32 = 16.0;
const RING_R: f32 = 16.0;
const RING_W: f32 = 4.0;
/// Neutral track shared by every progress ring in the app.
const RING_TRACK: Color = Color::white(0.14);
const RING_ICON: f32 = 12.0;

pub fn height(_st: &AppState) -> f32 {
    HEIGHT
}

/// The stat tiles always show on the pure local Today page (drives `Timer::Stats`).
pub fn shows_tiles(_st: &AppState) -> bool {
    true
}

pub fn draw(ui: &mut Ui, st: &mut AppState, area: Rect) {
    // Fixed layout height: the island's spring may still be opening.
    let area = Rect::new(area.x, area.y, area.w, HEIGHT);
    let compact = area.w < COMPACT_BELOW;
    let x = if compact { area.x } else { area.x + GRID_W + COL_GAP };
    let right = Rect::new(x, area.y, (area.right() - x).max(0.0), area.h);
    let left = Rect::new(area.x, area.y, GRID_W, area.h);
    if !compact {
        draw_weeks_grid(ui, st, left);
    }
    let card = super::card::pill_card(st, area);
    draw_tiles(ui, st, right, card);
}

// ------------------------------------------------------------------ the weeks

/// The date and five weeks from this Monday, with today highlighted.
fn draw_weeks_grid(ui: &mut Ui, st: &AppState, r: Rect) {
    let t = st.local;
    if !valid_date(&t) {
        return;
    }
    let locale = st.locale();
    let today = days_from_civil(t.year, t.month, t.day);
    let wd = weekday_long(weekday_from_days(today), locale);
    let weekday = match locale {
        Locale::En => wd.to_uppercase(),
        Locale::ZhCn => wd.to_string(),
    };
    ui.c.text(&weekday, Rect::new(r.x, r.y, r.w, 16.0), &TextStyle::caption().weight(Weight::Bold).color(st.accent));
    let date = fmt_month_day(t.month, t.day, locale);
    ui.c.text(&date, Rect::new(r.x, r.y + 16.0, r.w, 24.0), &TextStyle::value());

    // Every initial in one tone; weekend days are told apart by the dimmer numbers.
    let initials_st = TextStyle::caption().weight(Weight::Semibold).color(palette::TEXT_FAINT).center();
    for (col, s) in weekday_initials(locale).iter().enumerate() {
        ui.c.text(s, Rect::new(r.x + col as f32 * CELL_W, r.y + GRID_Y, CELL_W, INITIALS_H), &initials_st);
    }
    let top = r.y + GRID_Y + INITIALS_H;
    let start = grid_start(today);
    let num_st = TextStyle::footnote().tabular().center();
    let step = Color::white(0.2);
    for i in 0..GRID_DAYS {
        let day = start + i;
        let (row, col) = ((i / 7) as f32, (i % 7) as usize);
        let cell = Rect::new(r.x + col as f32 * CELL_W, top + row * CELL_H, CELL_W, CELL_H);
        let num = Rect::new(cell.x, cell.y, cell.w, 20.0);
        let c = Point::new(num.center().x, num.center().y);
        let (_, _, d) = civil_from_days(day);
        let label = d.to_string();
        if day == today {
            ui.c.fill_circle(c, 9.5, st.accent);
            ui.c.text(&label, num, &num_st.weight(Weight::Bold).color(ink_on(st.accent)));
        } else {
            let ink = if day < today {
                Color::white(0.32)
            } else if col >= 5 {
                palette::TEXT_DIM
            } else {
                Color::white(0.9)
            };
            let st_num = if d == 1 { num_st.weight(Weight::Bold) } else { num_st };
            ui.c.text(&label, num, &st_num.color(ink));
        }
        // Where a month starts: a step line between its 1st and the days before it.
        if d == 1 && i > 0 {
            let y = cell.y - 1.5;
            if row > 0.0 {
                ui.c.line(Point::new(cell.x, y), Point::new(r.x + GRID_W, y), step, 1.0);
            }
            if col > 0 {
                ui.c.line(Point::new(cell.x, y), Point::new(cell.x, y + CELL_H), step, 1.0);
                if row < 4.0 {
                    ui.c.line(Point::new(r.x, y + CELL_H), Point::new(cell.x, y + CELL_H), step, 1.0);
                }
            }
        }
    }
}

// ------------------------------------------------------------------ tiles

struct Tile {
    icon: Icon,
    label: &'static str,
    /// Ring fill fraction; `None` = track only (no meaningful fraction).
    frac: Option<f32>,
    color: Color,
    value: String,
    /// Preferred detail line, and a shorter fallback when it doesn't fit.
    detail: String,
    detail_short: String,
}

fn draw_tiles(ui: &mut Ui, st: &mut AppState, r: Rect, card: Option<(Rect, f32)>) {
    if r.w < 120.0 {
        return;
    }
    let locale = st.locale();
    let s = &st.stats;
    let battery = st.power.has_battery;
    let tiles = [
        cpu_tile(s, locale),
        memory_tile(s, locale),
        disk_tile(s, locale),
        if battery { battery_tile(&st.power, locale) } else { uptime_tile(st) },
    ];
    // With System on, each ring opens its module on the System page (uptime
    // lives under CPU there); without it the tiles are only to read.
    let modules = [Module::Cpu, Module::Memory, Module::Drives, if battery { Module::Battery } else { Module::Cpu }];
    let system = st.system_on();
    let rows = r.rows(2, TILE_GAP);
    for (i, tile) in tiles.iter().enumerate() {
        let row = rows[i / 2];
        let cell = row.columns(2, TILE_GAP)[i % 2];
        let resp = system.then(|| ui.button(wid_n("today-tile", i as u64), cell));
        draw_tile(ui, cell, tile, resp.is_some_and(|r| r.hovered), card);
        if resp.is_some_and(|r| r.clicked) {
            st.cmd(Command::OpenSystem(modules[i]));
        }
    }
}

fn draw_tile(ui: &mut Ui, r: Rect, t: &Tile, hovered: bool, card: Option<(Rect, f32)>) {
    super::card::fill_box(ui, card, r, TILE_RADIUS, if hovered { palette::SURFACE_HOVER } else { palette::SURFACE });
    let cy = r.center().y;
    let c = Point::new(r.x + 12.0 + RING_R, cy);
    match t.frac {
        Some(f) => ui.c.ring(c, RING_R, RING_W, f.clamp(0.0, 1.0), RING_TRACK, t.color),
        None => ui.c.stroke_circle(c, RING_R, RING_TRACK, RING_W),
    }
    ui.c.icon(t.icon, Rect::from_center(c, RING_ICON, RING_ICON), Color::white(0.72));

    // Text sits on the tile's fill, so the faintest tone here is TEXT_DIM.
    let tx = c.x + RING_R + 11.0;
    let tw = (r.right() - 10.0 - tx).max(0.0);
    ui.c.text(t.label, Rect::new(tx, cy - 26.0, tw, 15.0), &TextStyle::caption().weight(Weight::Semibold).color(palette::TEXT_DIM));
    let value_col = if t.value == PLACEHOLDER { palette::TEXT_DIM } else { palette::TEXT };
    ui.c.text(&t.value, Rect::new(tx, cy - 12.0, tw, 24.0), &TextStyle::value().tabular().color(value_col));
    if !t.detail.is_empty() {
        let st = TextStyle::caption().color(palette::TEXT_DIM);
        let fits = ui.c.measure(&t.detail, &st, 10_000.0).0 <= tw;
        let detail = if fits || t.detail_short.is_empty() { &t.detail } else { &t.detail_short };
        ui.c.text(detail, Rect::new(tx, cy + 11.0, tw, 15.0), &st);
    }
}

const PLACEHOLDER: &str = "–";

/// Ring colour for a "how full" fraction: white, then orange, then red.
fn load_color(f: f32) -> Color {
    if f >= 0.9 {
        palette::RED
    } else if f >= 0.75 {
        palette::ORANGE
    } else {
        Color::white(0.92)
    }
}

fn placeholder(icon: Icon, label: &'static str) -> Tile {
    Tile { icon, label, frac: None, color: Color::white(0.92), value: PLACEHOLDER.into(), detail: String::new(), detail_short: String::new() }
}

fn cpu_tile(s: &SysStats, locale: Locale) -> Tile {
    if !s.valid || !s.cpu.is_finite() {
        return placeholder(Icon::Cpu, "CPU");
    }
    let f = s.cpu.clamp(0.0, 1.0);
    let detail = match f {
        f if f < 0.10 => tr(locale, "Idle", "空闲"),
        f if f < 0.35 => tr(locale, "Light load", "轻载"),
        f if f < 0.70 => tr(locale, "Moderate", "中等"),
        f if f < 0.90 => tr(locale, "Busy", "繁忙"),
        _ => tr(locale, "Very busy", "高负载"),
    };
    Tile { icon: Icon::Cpu, label: "CPU", frac: Some(f), color: load_color(f), value: pct(f), detail: detail.into(), detail_short: String::new() }
}

fn memory_tile(s: &SysStats, locale: Locale) -> Tile {
    let label = tr(locale, "Memory", "内存");
    if !s.valid || s.mem_total == 0 {
        return placeholder(Icon::Memory, label);
    }
    let f = (s.mem_used as f64 / s.mem_total as f64).clamp(0.0, 1.0) as f32;
    let detail = format!("{} / {}", gb_one_decimal(s.mem_used), fmt_bytes(s.mem_total));
    let short = gb_one_decimal(s.mem_used) + " GB";
    Tile { icon: Icon::Memory, label, frac: Some(f), color: load_color(f), value: pct(f), detail, detail_short: short }
}

fn disk_tile(s: &SysStats, locale: Locale) -> Tile {
    let label = tr(locale, "Disk", "磁盘");
    if !s.valid || s.disk_total == 0 {
        return placeholder(Icon::Disk, label);
    }
    let free = s.disk_free.min(s.disk_total);
    let used = 1.0 - (free as f64 / s.disk_total as f64) as f32;
    let detail = match locale {
        Locale::En => format!("free of {}", fmt_bytes(s.disk_total)),
        Locale::ZhCn => format!("可用 / 共 {}", fmt_bytes(s.disk_total)),
    };
    Tile { icon: Icon::Disk, label, frac: Some(used), color: load_color(used), value: fmt_bytes(free), detail, detail_short: tr(locale, "free", "可用").into() }
}

fn battery_tile(p: &PowerState, locale: Locale) -> Tile {
    let percent = p.percent.min(100);
    let f = percent as f32 / 100.0;
    let (detail, color) = if p.charging {
        (tr(locale, "Charging", "充电中"), palette::GREEN)
    } else if p.on_ac {
        (if percent >= 99 { tr(locale, "Fully charged", "已充满") } else { tr(locale, "Plugged in", "已接通电源") }, palette::GREEN)
    } else if percent <= 20 {
        (tr(locale, "Low battery", "电量低"), palette::RED)
    } else if p.saver {
        (tr(locale, "Battery saver", "低电量模式"), palette::YELLOW)
    } else {
        (tr(locale, "On battery", "使用电池"), Color::white(0.92))
    };
    let short = if p.charging || p.on_ac { tr(locale, "Plugged in", "已接电源") } else { tr(locale, "On battery", "电池供电") };
    Tile {
        icon: if p.charging { Icon::Bolt } else { Icon::Battery },
        label: tr(locale, "Battery", "电池"),
        frac: Some(f),
        color,
        value: format!("{percent}%"),
        detail: detail.into(),
        detail_short: short.into(),
    }
}

fn uptime_tile(st: &AppState) -> Tile {
    let locale = st.locale();
    let label = tr(locale, "Uptime", "已运行");
    let s = &st.stats;
    if !s.valid {
        return placeholder(Icon::Clock, label);
    }
    let (detail, detail_short) = boot_label(&st.local, s.uptime_s, st.settings.use_24h, locale).unwrap_or_default();
    Tile { icon: Icon::Clock, label, frac: None, color: Color::white(0.92), value: fmt_uptime(s.uptime_s, locale), detail, detail_short }
}

// ------------------------------------------------------------------ formatting

fn pct(f: f32) -> String {
    format!("{}%", (f * 100.0).round().clamp(0.0, 100.0) as i32)
}

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

/// "6.1" (GiB, one decimal).
fn gb_one_decimal(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / GIB)
}

/// Compact size with unit: "640 MB", "8.4 GB", "212 GB", "1.8 TB"
/// (binary units, as Explorer shows them).
fn fmt_bytes(bytes: u64) -> String {
    let gb = bytes as f64 / GIB;
    if gb >= 1000.0 {
        let tb = gb / 1024.0;
        if tb >= 10.0 {
            format!("{tb:.0} TB")
        } else {
            format!("{tb:.1} TB")
        }
    } else if gb >= 10.0 {
        format!("{gb:.0} GB")
    } else if gb >= 1.0 {
        format!("{gb:.1} GB")
    } else {
        format!("{:.0} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

/// "3d 4h", "5h 12m", "42m" (or localized Chinese equivalent).
fn fmt_uptime(secs: u64, locale: Locale) -> String {
    let (d, h, m) = (secs / 86_400, (secs / 3600) % 24, (secs / 60) % 60);
    match locale {
        Locale::En => {
            if d > 0 {
                format!("{d}d {h}h")
            } else if h > 0 {
                format!("{h}h {m}m")
            } else {
                format!("{m}m")
            }
        }
        Locale::ZhCn => {
            if d > 0 {
                format!("{d}天{h}小时")
            } else if h > 0 {
                format!("{h}小时{m}分")
            } else {
                format!("{m}分钟")
            }
        }
    }
}

/// When the PC booted: ("Since 09:14", "Since today"), ("Since Mon 09:14",
/// "Since Mon") or ("Since 3 Oct", same) — full text plus a narrow fallback.
fn boot_label(now: &LocalDateTime, uptime_s: u64, use_24h: bool, locale: Locale) -> Option<(String, String)> {
    if !valid_date(now) {
        return None;
    }
    let today = days_from_civil(now.year, now.month, now.day);
    let now_s = today * 86_400 + now.hour as i64 * 3600 + now.minute as i64 * 60 + now.second as i64;
    let boot_s = now_s - i64::try_from(uptime_s).ok()?;
    let boot_day = boot_s.div_euclid(86_400);
    let sod = boot_s.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(boot_day);
    let boot = LocalDateTime { year, month, day, hour: (sod / 3600) as u8, minute: ((sod / 60) % 60) as u8, second: (sod % 60) as u8 };
    let clock = fmt_clock(&boot, use_24h);
    let ago = today - boot_day;
    let prefix = tr(locale, "Since ", "始于 ");
    Some(if ago <= 0 {
        (format!("{prefix}{clock}"), tr(locale, "Since today", "始于今日").to_string())
    } else if ago < 7 {
        let wd = weekday_short(weekday_from_days(boot_day), locale);
        (format!("{prefix}{wd} {clock}"), format!("{prefix}{wd}"))
    } else {
        let s = format!("{prefix}{}", fmt_month_day_short(month, day, locale));
        (s.clone(), s)
    })
}

/// The app fills `local` from GetLocalTime; guard against the zeroed default.
fn valid_date(t: &LocalDateTime) -> bool {
    (1..=12).contains(&t.month) && t.day >= 1
}

/// Text colour that stays legible on an accent fill.
fn ink_on(fill: Color) -> Color {
    if fill.luminance() > 0.6 {
        palette::ON_ACCENT_DARK
    } else {
        palette::ON_ACCENT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dt(year: i32, month: u8, day: u8, hour: u8, minute: u8) -> LocalDateTime {
        LocalDateTime { year, month, day, hour, minute, second: 0 }
    }

    #[test]
    fn sizes_and_uptime() {
        assert_eq!(fmt_bytes(212 * 1024 * 1024 * 1024), "212 GB");
        assert_eq!(fmt_bytes((8.4 * GIB) as u64), "8.4 GB");
        assert_eq!(fmt_bytes(640 * 1024 * 1024), "640 MB");
        assert_eq!(fmt_bytes((1.8 * 1024.0 * GIB) as u64), "1.8 TB");
        assert_eq!(gb_one_decimal((6.1 * GIB) as u64), "6.1");
        assert_eq!(fmt_bytes((15.8 * GIB) as u64), "16 GB");
        assert_eq!(fmt_uptime(3 * 86_400 + 4 * 3600 + 59, Locale::En), "3d 4h");
        assert_eq!(fmt_uptime(5 * 3600 + 12 * 60, Locale::En), "5h 12m");
        assert_eq!(fmt_uptime(42 * 60 + 5, Locale::En), "42m");
        assert_eq!(fmt_uptime(3 * 86_400 + 4 * 3600 + 59, Locale::ZhCn), "3天4小时");
        assert_eq!(fmt_uptime(42 * 60 + 5, Locale::ZhCn), "42分钟");
        assert_eq!(pct(0.234), "23%");
    }

    #[test]
    fn boot_labels() {
        let now = dt(2026, 10, 24, 10, 30); // Saturday
        let (full, short) = boot_label(&now, 3600, true, Locale::En).unwrap();
        assert_eq!((full.as_str(), short.as_str()), ("Since 09:30", "Since today"));
        let (full, short) = boot_label(&now, 5 * 86_400, true, Locale::En).unwrap();
        assert_eq!((full.as_str(), short.as_str()), ("Since Mon 10:30", "Since Mon"));
        let (full, _) = boot_label(&now, 30 * 86_400, true, Locale::En).unwrap();
        assert_eq!(full, "Since 24 Sep");
        let (full, short) = boot_label(&now, 3600, true, Locale::ZhCn).unwrap();
        assert_eq!((full.as_str(), short.as_str()), ("始于 09:30", "始于今日"));
        let (full, short) = boot_label(&now, 5 * 86_400, true, Locale::ZhCn).unwrap();
        assert_eq!((full.as_str(), short.as_str()), ("始于 周一 10:30", "始于 周一"));
        let (full, _) = boot_label(&now, 30 * 86_400, true, Locale::ZhCn).unwrap();
        assert_eq!(full, "始于 9月24日");
        assert!(boot_label(&LocalDateTime::default(), 10, true, Locale::En).is_none());
    }

    #[test]
    fn today_always_shows_local_tiles_and_five_week_grid_dates() {
        let st = AppState::new(poni_core::settings::Settings::default(), poni_core::store::Store::default());
        assert!(shows_tiles(&st));
        let wed = days_from_civil(2026, 10, 28);
        let start = grid_start(wed);
        assert_eq!(civil_from_days(start), (2026, 10, 26), "Monday of today's week");
        assert_eq!(civil_from_days(start + GRID_DAYS - 1), (2026, 11, 29), "last day of 5-week grid");
    }
}
