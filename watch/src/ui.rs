//! Watch faces and app screens drawn with `gfx::Band` primitives.

use core::fmt::{self, Write};

use crate::apps::{self, Stats, TimerPhase, WatchState};
use crate::fonts::{Font, LARGE, MEDIUM, SMALL};
use crate::gfx::{self, Band, Color};
use crate::rtc::DateTime;
use crate::trig;

pub const BG: Color = gfx::rgb(4, 6, 10);
pub const CARD: Color = gfx::rgb(18, 22, 32);
pub const TRACK: Color = gfx::rgb(38, 44, 58);
pub const FG: Color = gfx::rgb(245, 247, 250);
pub const MUTED: Color = gfx::rgb(120, 132, 150);
pub const DIM: Color = gfx::rgb(60, 68, 82);
pub const ACCENT: Color = gfx::rgb(255, 149, 0);
pub const ACCENT_BLUE: Color = gfx::rgb(64, 156, 255);
pub const GREEN: Color = gfx::rgb(64, 214, 150);
pub const CYAN: Color = gfx::rgb(80, 200, 230);
pub const YELLOW: Color = gfx::rgb(250, 210, 70);
pub const RED: Color = gfx::rgb(255, 95, 95);
pub const VIOLET: Color = gfx::rgb(150, 140, 255);
pub const LIME: Color = gfx::rgb(170, 220, 90);
pub const ICON_FG: Color = gfx::rgb(10, 12, 18);

pub const FACE_COUNT: usize = 3;

pub struct TextBuf<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> TextBuf<N> {
    pub fn new() -> Self {
        Self {
            buf: [0u8; N],
            len: 0,
        }
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

impl<const N: usize> fmt::Write for TextBuf<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let end = self.len + bytes.len();
        if end > N {
            return Err(fmt::Error);
        }
        self.buf[self.len..end].copy_from_slice(bytes);
        self.len = end;
        Ok(())
    }
}

pub fn weekday_name(wd: u8) -> &'static str {
    match wd % 7 {
        0 => "SUN",
        1 => "MON",
        2 => "TUE",
        3 => "WED",
        4 => "THU",
        5 => "FRI",
        _ => "SAT",
    }
}

pub fn month_name(m: u8) -> &'static str {
    match m {
        1 => "JAN",
        2 => "FEB",
        3 => "MAR",
        4 => "APR",
        5 => "MAY",
        6 => "JUN",
        7 => "JUL",
        8 => "AUG",
        9 => "SEP",
        10 => "OCT",
        11 => "NOV",
        _ => "DEC",
    }
}

fn text_center_xy(b: &mut Band, x: i32, y: i32, font: &Font, text: &str, color: Color) {
    let w = gfx::text_width(font, text);
    let top = y - font.line_height as i32 / 2;
    b.draw_text(x - w / 2, top, font, text, color);
}

fn draw_progress(b: &mut Band, x: i32, y: i32, w: i32, h: i32, pct: i32, color: Color) {
    let r = h / 2;
    b.fill_round_rect(x, y, w, h, r, TRACK);
    let pct = pct.clamp(0, 100);
    if pct > 0 {
        let pw = (w * pct / 100).max(h);
        b.fill_round_rect(x, y, pw, h, r, color);
    }
}

fn battery_label(stats: &Stats) -> &'static str {
    if stats.charging {
        "CHARGING"
    } else if stats.vbus_in {
        "USB"
    } else if stats.battery_pct >= 0 {
        "BATTERY"
    } else {
        "NO BATTERY"
    }
}

fn fmt_pct(stats: &Stats) -> TextBuf<8> {
    let mut s = TextBuf::<8>::new();
    if stats.battery_pct >= 0 {
        let _ = write!(s, "{}%", stats.battery_pct);
    } else {
        let _ = write!(s, "--%");
    }
    s
}

fn battery_color(stats: &Stats) -> Color {
    if stats.charging || stats.vbus_in {
        CYAN
    } else if stats.battery_pct <= 15 {
        RED
    } else {
        GREEN
    }
}

fn fmt_mmss(ms: u32) -> TextBuf<8> {
    let total_secs = (ms / 1000) as u32;
    let mins = (total_secs / 60).min(99);
    let secs = total_secs % 60;
    let mut s = TextBuf::<8>::new();
    let _ = write!(s, "{:02}:{:02}", mins, secs);
    s
}

// ---------------------------------------------------------------------------
// Faces
// ---------------------------------------------------------------------------

pub fn draw_face(b: &mut Band, face: usize, dt: &DateTime, state: &WatchState) {
    match face % FACE_COUNT {
        0 => draw_minimal(b, dt, state),
        1 => draw_dashboard(b, dt, state),
        _ => draw_analog(b, dt, state),
    }
}

pub fn face_name(face: usize) -> &'static str {
    match face % FACE_COUNT {
        0 => "MINIMAL",
        1 => "INFO DASHBOARD",
        _ => "ANALOG",
    }
}

/// Face 0: Minimal — big HH:MM, weekday/date header, seconds, bottom stats.
pub fn draw_minimal(b: &mut Band, dt: &DateTime, state: &WatchState) {
    b.clear(BG);

    b.draw_text_centered(205, 52, &MEDIUM, weekday_name(dt.weekday), ACCENT);

    let mut date = TextBuf::<16>::new();
    let _ = write!(date, "{} {} {}", dt.day, month_name(dt.month), dt.year);
    b.draw_text_centered(205, 96, &SMALL, date.as_str(), MUTED);

    let mut time = TextBuf::<8>::new();
    let _ = write!(time, "{:02}:{:02}", dt.hour, dt.minute);
    let tw = gfx::text_width(&LARGE, time.as_str());
    b.draw_text((410 - tw) / 2, 150, &LARGE, time.as_str(), FG);

    let mut sec = TextBuf::<8>::new();
    let _ = write!(sec, "{:02}", dt.second);
    b.draw_text_centered(205, 286, &MEDIUM, sec.as_str(), ACCENT_BLUE);

    b.fill_rect(55, 360, 300, 1, TRACK);

    let mut steps = TextBuf::<12>::new();
    let _ = write!(steps, "{}", state.stats.steps);
    b.draw_text(55, 384, &SMALL, "STEPS", MUTED);
    b.draw_text(55, 408, &MEDIUM, steps.as_str(), FG);

    let pct = fmt_pct(&state.stats);
    b.draw_text_right(355, 384, &SMALL, battery_label(&state.stats), MUTED);
    b.draw_text_right(355, 408, &MEDIUM, pct.as_str(), battery_color(&state.stats));

    b.draw_text_centered(205, 462, &SMALL, "BOOT: FACES   PWR: MENU", DIM);
}

/// Face 1: Info Dashboard — big clock + 2x2 complication tiles + day progress.
pub fn draw_dashboard(b: &mut Band, dt: &DateTime, state: &WatchState) {
    b.clear(BG);

    let mut time = TextBuf::<8>::new();
    let _ = write!(time, "{:02}:{:02}", dt.hour, dt.minute);
    b.draw_text(26, 18, &LARGE, time.as_str(), FG);

    b.draw_text_right(384, 32, &MEDIUM, weekday_name(dt.weekday), ACCENT);

    let mut date = TextBuf::<16>::new();
    let _ = write!(date, "{} {}", dt.day, month_name(dt.month));
    b.draw_text_right(384, 74, &SMALL, date.as_str(), MUTED);

    let mut sec = TextBuf::<8>::new();
    let _ = write!(sec, "{:02}", dt.second);
    b.draw_text_right(384, 102, &MEDIUM, sec.as_str(), ACCENT_BLUE);

    // Battery card.
    let pct = fmt_pct(&state.stats);
    let bpct = state.stats.battery_pct.clamp(0, 100) as i32;
    draw_card(
        b,
        24,
        160,
        172,
        114,
        "BATTERY",
        pct.as_str(),
        battery_sub(&state.stats),
        battery_color(&state.stats),
        bpct,
    );

    // Steps card.
    let mut steps = TextBuf::<12>::new();
    let _ = write!(steps, "{}", state.stats.steps);
    let step_pct = ((state.stats.steps.min(8000) * 100 / 8000) as i32).clamp(0, 100);
    draw_card(
        b,
        214,
        160,
        172,
        114,
        "STEPS",
        steps.as_str(),
        "GOAL 8000",
        YELLOW,
        step_pct,
    );

    // Alarm card.
    let alarm_sub = if state.alarm.enabled { "ON" } else { "OFF" };
    let alarm_val = if state.alarm.enabled {
        let mut s = TextBuf::<8>::new();
        let _ = write!(s, "{:02}:{:02}", state.alarm.hour, state.alarm.minute);
        s
    } else {
        let mut s = TextBuf::<8>::new();
        let _ = write!(s, "--:--");
        s
    };
    let alarm_color = if state.alarm.enabled { RED } else { MUTED };
    draw_card(
        b,
        24,
        286,
        172,
        114,
        "ALARM",
        alarm_val.as_str(),
        alarm_sub,
        alarm_color,
        if state.alarm.enabled { 100 } else { 0 },
    );

    // Timer card.
    let (timer_val, timer_sub, timer_pct, timer_color) = timer_card(state);
    draw_card(
        b,
        214,
        286,
        172,
        114,
        "TIMER",
        timer_val.as_str(),
        timer_sub,
        timer_color,
        timer_pct,
    );

    // Day progress bar.
    let day_secs = dt.hour as i32 * 3600 + dt.minute as i32 * 60 + dt.second as i32;
    draw_progress(b, 24, 424, 362, 6, day_secs * 100 / 86400, ACCENT);

    b.draw_text_centered(205, 450, &SMALL, "BOOT: FACES   PWR: MENU", DIM);
}

fn battery_sub(stats: &Stats) -> &'static str {
    if stats.charging {
        "CHARGING"
    } else if stats.vbus_in {
        "USB POWER"
    } else if stats.battery_pct >= 0 {
        "ON BATT"
    } else {
        "MISSING"
    }
}

fn timer_card(state: &WatchState) -> (TextBuf<10>, &'static str, i32, Color) {
    let t = &state.timer;
    let mut val = TextBuf::<10>::new();
    match t.phase {
        TimerPhase::Idle => {
            let _ = write!(val, "{} MIN", t.preset_min());
            (val, "READY", 0, MUTED)
        }
        TimerPhase::Running | TimerPhase::Paused => {
            let rem = t.remaining_now_ms();
            let _ = write!(val, "{:02}:{:02}", rem / 60000, (rem / 1000) % 60);
            let sub = if t.phase == TimerPhase::Running {
                "RUNNING"
            } else {
                "PAUSED"
            };
            let pct = 100 - (rem.min(t.preset_ms()) * 100 / t.preset_ms().max(1)) as i32;
            (val, sub, pct, CYAN)
        }
        TimerPhase::Done => {
            let _ = write!(val, "TIME UP");
            (val, "DONE", 100, ACCENT)
        }
    }
}

fn draw_card(
    b: &mut Band,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    value: &str,
    sub: &str,
    accent: Color,
    progress: i32,
) {
    b.fill_round_rect(x, y, w, h, 26, CARD);
    b.draw_text(x + 18, y + 12, &SMALL, label, MUTED);
    b.draw_text_right(x + w - 18, y + 12, &SMALL, sub, gfx::rgb(80, 92, 110));
    b.draw_text(x + 16, y + 38, &MEDIUM, value, FG);
    draw_progress(b, x + 18, y + 86, w - 36, 8, progress, accent);
}

/// Face 2: Analog Classic — dial, 60 ticks, hour/minute/second hands, date.
pub fn draw_analog(b: &mut Band, dt: &DateTime, state: &WatchState) {
    b.clear(BG);
    let cx = 205;
    let cy = 244;

    b.stroke_circle(cx, cy, 168, 2, gfx::rgb(44, 52, 68));
    b.stroke_circle(cx, cy, 159, 1, gfx::rgb(22, 28, 40));

    for i in 0..60 {
        let ang = i * 6;
        let s = trig::sin_deg(ang);
        let c = trig::cos_deg(ang);
        let major = i % 5 == 0;
        let (r0, thick, color) = if major {
            let col = if i == 0 { ACCENT } else { FG };
            (147, 4, col)
        } else {
            (154, 1, gfx::rgb(95, 108, 128))
        };
        let r1 = 162;
        let x0 = cx + r0 * s / 10000;
        let y0 = cy - r0 * c / 10000;
        let x1 = cx + r1 * s / 10000;
        let y1 = cy - r1 * c / 10000;
        b.draw_line(x0, y0, x1, y1, thick, color);
    }

    text_center_xy(b, cx, cy - 126, &SMALL, "12", MUTED);
    text_center_xy(b, cx + 126, cy, &SMALL, "3", MUTED);
    text_center_xy(b, cx, cy + 126, &SMALL, "6", MUTED);
    text_center_xy(b, cx - 126, cy, &SMALL, "9", MUTED);

    let hour_ang = (dt.hour % 12) as i32 * 30 + dt.minute as i32 / 2;
    let min_ang = dt.minute as i32 * 6 + dt.second as i32 / 10;
    let sec_ang = dt.second as i32 * 6;

    draw_hand(b, cx, cy, hour_ang, 82, 8, FG);
    draw_hand(b, cx, cy, min_ang, 120, 5, FG);
    draw_hand_tail(b, cx, cy, sec_ang, 132, 26, 2, ACCENT);

    b.fill_circle(cx, cy, 9, FG);
    b.fill_circle(cx, cy, 5, BG);
    b.fill_circle(cx, cy, 3, ACCENT);

    let mut date = TextBuf::<20>::new();
    let _ = write!(date, "{} {} {}", weekday_name(dt.weekday), dt.day, month_name(dt.month));
    b.draw_text_centered(205, 424, &SMALL, date.as_str(), MUTED);

    let mut footer = TextBuf::<32>::new();
    let pct = fmt_pct(&state.stats);
    let _ = write!(
        footer,
        "STEPS {}    BAT {}",
        state.stats.steps,
        pct.as_str()
    );
    b.draw_text_centered(205, 458, &SMALL, footer.as_str(), DIM);
}

fn draw_hand(b: &mut Band, cx: i32, cy: i32, ang: i32, len: i32, thick: i32, color: Color) {
    let s = trig::sin_deg(ang);
    let c = trig::cos_deg(ang);
    let ex = cx + len * s / 10000;
    let ey = cy - len * c / 10000;
    b.draw_line(cx, cy, ex, ey, thick, color);
}

fn draw_hand_tail(
    b: &mut Band,
    cx: i32,
    cy: i32,
    ang: i32,
    len: i32,
    tail: i32,
    thick: i32,
    color: Color,
) {
    let s = trig::sin_deg(ang);
    let c = trig::cos_deg(ang);
    let ex = cx + len * s / 10000;
    let ey = cy - len * c / 10000;
    let tx = cx - tail * s / 10000;
    let ty = cy + tail * c / 10000;
    b.draw_line(tx, ty, ex, ey, thick, color);
}

/// Face picker: full preview + top banner with controls.
pub fn draw_face_picker(b: &mut Band, face: usize, dt: &DateTime, state: &WatchState) {
    draw_face(b, face, dt, state);
    b.fill_round_rect(52, 8, 306, 28, 14, gfx::rgb(30, 36, 50));
    text_center_xy(b, 205, 22, &SMALL, "BOOT: NEXT  PWR: SET", gfx::rgb(200, 208, 222));
}

// ---------------------------------------------------------------------------
// Menu & apps
// ---------------------------------------------------------------------------

pub struct MenuEntry {
    pub title: &'static str,
    pub icon: &'static str,
    pub color: Color,
}

pub const MENU: [MenuEntry; 8] = [
    MenuEntry { title: "FACES", icon: "F", color: ACCENT },
    MenuEntry { title: "XIAOZHI AI", icon: "X", color: ACCENT_BLUE },
    MenuEntry { title: "STOPWATCH", icon: "S", color: GREEN },
    MenuEntry { title: "TIMER", icon: "T", color: CYAN },
    MenuEntry { title: "ALARM", icon: "A", color: RED },
    MenuEntry { title: "STEPS", icon: "P", color: YELLOW },
    MenuEntry { title: "SETTINGS", icon: "G", color: VIOLET },
    MenuEntry { title: "BATTERY", icon: "B", color: LIME },
];

pub fn draw_menu(b: &mut Band, selected: usize, dt: &DateTime) {
    b.clear(BG);

    b.draw_text(36, 22, &MEDIUM, "MENU", FG);
    let mut time = TextBuf::<8>::new();
    let _ = write!(time, "{:02}:{:02}", dt.hour, dt.minute);
    b.draw_text_right(376, 26, &SMALL, time.as_str(), MUTED);

    for i in 0..MENU.len() {
        let y0 = 74 + i as i32 * 48;
        let e = &MENU[i];
        if i == selected {
            b.fill_round_rect(22, y0 - 2, 366, 46, 16, CARD);
            b.fill_round_rect(30, y0 + 11, 4, 20, 2, e.color);
        }
        b.fill_round_rect(44, y0 + 3, 32, 32, 10, e.color);
        text_center_xy(b, 60, y0 + 19, &MEDIUM, e.icon, ICON_FG);
        let col = if i == selected { FG } else { gfx::rgb(170, 180, 196) };
        b.draw_text(90, y0 + 4, &MEDIUM, e.title, col);
    }

    b.draw_text_centered(205, 468, &SMALL, "BOOT: NEXT   PWR: SELECT", DIM);
}

pub fn draw_app(b: &mut Band, idx: usize, dt: &DateTime, state: &WatchState) {
    b.clear(BG);
    match idx {
        apps::APP_XIAOZHI => draw_app_xiaozhi(b, dt),
        apps::APP_STOPWATCH => draw_app_stopwatch(b, dt, state),
        apps::APP_TIMER => draw_app_timer(b, dt, state),
        apps::APP_ALARM => draw_app_alarm(b, dt, state),
        apps::APP_STEPS => draw_app_steps(b, dt, state),
        apps::APP_SETTINGS => draw_app_settings(b, dt, state),
        apps::APP_BATTERY => draw_app_battery(b, dt, state),
        _ => draw_app_placeholder(b, idx, dt),
    }
}

fn draw_app_header(b: &mut Band, title: &str, dt: &DateTime) {
    b.draw_text_centered(205, 62, &MEDIUM, title, FG);
    let mut time = TextBuf::<8>::new();
    let _ = write!(time, "{:02}:{:02}", dt.hour, dt.minute);
    b.draw_text_right(378, 24, &SMALL, time.as_str(), MUTED);
}

fn draw_hints(b: &mut Band, lines: &[&str]) {
    let n = lines.len() as i32;
    let start = 480 - (n - 1) * 24;
    for (i, line) in lines.iter().enumerate() {
        b.draw_text_centered(205, start + i as i32 * 24, &SMALL, line, MUTED);
    }
}

fn draw_app_header_icon(b: &mut Band, idx: usize) {
    let e = &MENU[idx % MENU.len()];
    b.fill_round_rect(161, 92, 88, 88, 26, e.color);
    text_center_xy(b, 205, 136, &MEDIUM, e.icon, ICON_FG);
    b.draw_text_centered(205, 208, &MEDIUM, e.title, FG);
}

fn draw_app_xiaozhi(b: &mut Band, dt: &DateTime) {
    draw_app_header_icon(b, apps::APP_XIAOZHI);
    b.draw_text_centered(205, 272, &SMALL, "ORIGINAL XIAOZHI v2.6.0", MUTED);
    b.draw_text_centered(205, 300, &SMALL, "WI-FI 2.4 GHZ + ACCOUNT NEEDED", MUTED);
    b.draw_text_centered(205, 356, &SMALL, "PWR: LAUNCH", ACCENT);
    b.draw_text_centered(205, 384, &SMALL, "BOOT: BACK", MUTED);
    let mut time = TextBuf::<8>::new();
    let _ = write!(time, "{:02}:{:02}", dt.hour, dt.minute);
    b.draw_text_centered(205, 456, &SMALL, time.as_str(), gfx::rgb(80, 92, 108));
}

fn draw_app_placeholder(b: &mut Band, idx: usize, dt: &DateTime) {
    draw_app_header_icon(b, idx);
    b.draw_text_centered(205, 286, &SMALL, "IN DEVELOPMENT", MUTED);
    b.draw_text_centered(205, 314, &SMALL, "COMING IN NEXT PHASE", gfx::rgb(80, 92, 110));
    b.draw_text_centered(205, 384, &SMALL, "PWR: BACK", MUTED);
    let mut time = TextBuf::<8>::new();
    let _ = write!(time, "{:02}:{:02}", dt.hour, dt.minute);
    b.draw_text_centered(205, 456, &SMALL, time.as_str(), gfx::rgb(80, 92, 108));
}

fn draw_app_stopwatch(b: &mut Band, dt: &DateTime, state: &WatchState) {
    draw_app_header(b, "STOPWATCH", dt);

    let el = state.stopwatch.elapsed_ms();
    let total_secs = (el / 1000).min(99 * 60 + 59) as u32;
    let mut main = TextBuf::<8>::new();
    let _ = write!(main, "{:02}:{:02}", total_secs / 60, total_secs % 60);
    let tw = gfx::text_width(&LARGE, main.as_str());
    b.draw_text((410 - tw) / 2, 118, &LARGE, main.as_str(), FG);

    let mut cs = TextBuf::<8>::new();
    let _ = write!(cs, "{:02}", (el / 10) % 100);
    b.draw_text_centered(205, 270, &MEDIUM, cs.as_str(), ACCENT);

    if state.stopwatch.running() {
        b.draw_text_centered(205, 326, &SMALL, "RUNNING", GREEN);
    } else {
        b.draw_text_centered(205, 326, &SMALL, "STOPPED", MUTED);
    }

    draw_hints(b, &["BOOT: START/STOP  PWR: RESET", "HOLD PWR: BACK"]);
}

fn draw_app_timer(b: &mut Band, dt: &DateTime, state: &WatchState) {
    draw_app_header(b, "TIMER", dt);
    let t = &state.timer;
    let rem = if t.phase == TimerPhase::Idle {
        t.preset_ms()
    } else {
        t.remaining_now_ms()
    };
    let text = fmt_mmss(rem);
    let tw = gfx::text_width(&LARGE, text.as_str());
    b.draw_text((410 - tw) / 2, 118, &LARGE, text.as_str(), FG);

    let (status, color) = match t.phase {
        TimerPhase::Idle => ("READY", MUTED),
        TimerPhase::Running => ("RUNNING", GREEN),
        TimerPhase::Paused => ("PAUSED", YELLOW),
        TimerPhase::Done => ("TIME UP", ACCENT),
    };
    b.draw_text_centered(205, 292, &MEDIUM, status, color);

    if t.phase == TimerPhase::Idle {
        let mut s = TextBuf::<24>::new();
        let _ = write!(s, "DURATION {} MIN", t.preset_min());
        b.draw_text_centered(205, 344, &SMALL, s.as_str(), MUTED);
    }

    match t.phase {
        TimerPhase::Idle => draw_hints(b, &["BOOT: DURATION  PWR: START", "HOLD PWR: BACK"]),
        TimerPhase::Running => draw_hints(b, &["BOOT: PAUSE  PWR: RESET", "HOLD PWR: BACK"]),
        TimerPhase::Paused => draw_hints(b, &["BOOT: RESUME  PWR: RESET", "HOLD PWR: BACK"]),
        TimerPhase::Done => draw_hints(b, &["BOOT OR PWR: OK", "HOLD PWR: BACK"]),
    }
}

fn draw_app_alarm(b: &mut Band, dt: &DateTime, state: &WatchState) {
    draw_app_header(b, "ALARM", dt);
    let a = &state.alarm;
    let mut time = TextBuf::<8>::new();
    let _ = write!(time, "{:02}:{:02}", a.hour, a.minute);
    let tw = gfx::text_width(&LARGE, time.as_str());
    b.draw_text((410 - tw) / 2, 118, &LARGE, time.as_str(), FG);

    if state.alarm_ringing {
        b.draw_text_centered(205, 292, &MEDIUM, "ALARM!", ACCENT);
        draw_hints(b, &["PWR OR BOOT: DISMISS", "HOLD PWR: BACK"]);
    } else {
        if a.enabled {
            b.draw_text_centered(205, 292, &MEDIUM, "ON", GREEN);
        } else {
            b.draw_text_centered(205, 292, &MEDIUM, "OFF", MUTED);
        }
        draw_hints(
            b,
            &[
                "BOOT: +HOUR  PWR: +MINUTE",
                "HOLD BOOT: ON/OFF",
                "HOLD PWR: BACK",
            ],
        );
    }
}

fn draw_app_steps(b: &mut Band, dt: &DateTime, state: &WatchState) {
    draw_app_header(b, "STEPS", dt);
    let mut s = TextBuf::<12>::new();
    let _ = write!(s, "{}", state.stats.steps);
    let tw = gfx::text_width(&LARGE, s.as_str());
    b.draw_text((410 - tw) / 2, 130, &LARGE, s.as_str(), FG);
    b.draw_text_centered(205, 276, &SMALL, "GOAL 8000", MUTED);
    let pct = ((state.stats.steps.min(8000) * 100 / 8000) as i32).clamp(0, 100);
    draw_progress(b, 60, 308, 290, 10, pct, YELLOW);
    b.draw_text_centered(205, 350, &SMALL, "PEDOMETER NEEDS QMI8658 IMU", gfx::rgb(80, 92, 110));
    b.draw_text_centered(205, 378, &SMALL, "NEXT PHASE", gfx::rgb(80, 92, 110));
    draw_hints(b, &["PWR: BACK"]);
}

fn draw_app_settings(b: &mut Band, dt: &DateTime, state: &WatchState) {
    draw_app_header(b, "SETTINGS", dt);

    b.fill_round_rect(32, 130, 346, 150, 26, CARD);
    b.draw_text(54, 146, &SMALL, "BRIGHTNESS", MUTED);
    let mut bp = TextBuf::<8>::new();
    let _ = write!(bp, "{}%", state.brightness_pct());
    b.draw_text(54, 174, &MEDIUM, bp.as_str(), FG);
    draw_progress(b, 54, 240, 302, 10, state.brightness_pct() as i32, ACCENT);

    b.fill_round_rect(32, 304, 346, 96, 26, CARD);
    b.draw_text(54, 318, &SMALL, "WATCH FACE", MUTED);
    b.draw_text(54, 346, &MEDIUM, face_name(state.face), FG);

    draw_hints(b, &["BOOT: BRIGHTNESS  PWR: BACK"]);
}

fn draw_app_battery(b: &mut Band, dt: &DateTime, state: &WatchState) {
    draw_app_header(b, "BATTERY", dt);
    let pct = fmt_pct(&state.stats);
    let tw = gfx::text_width(&LARGE, pct.as_str());
    b.draw_text((410 - tw) / 2, 108, &LARGE, pct.as_str(), battery_color(&state.stats));

    let mv = state.stats.battery_mv;
    let mut volt = TextBuf::<16>::new();
    if mv > 0 {
        let _ = write!(volt, "{}.{:02} V", mv / 1000, (mv % 1000) / 10);
    } else {
        let _ = write!(volt, "-- V");
    }
    b.draw_text_centered(205, 238, &MEDIUM, volt.as_str(), FG);

    let status = if !state.stats.vbus_in && state.stats.battery_pct < 0 {
        "NO BATTERY"
    } else if state.stats.charging {
        "CHARGING"
    } else if state.stats.vbus_in {
        "USB POWER"
    } else {
        "ON BATTERY"
    };
    b.draw_text_centered(205, 300, &MEDIUM, status, MUTED);

    let mut diag = TextBuf::<40>::new();
    let _ = write!(diag, "PMU AXP2101 AT 0x34");
    b.draw_text_centered(205, 354, &SMALL, diag.as_str(), gfx::rgb(80, 92, 110));
    let mut diag2 = TextBuf::<40>::new();
    if state.stats.vbus_in {
        let _ = write!(diag2, "VBUS {}.{:02} V", state.stats.vbus_mv / 1000, (state.stats.vbus_mv % 1000) / 10);
    } else {
        let _ = write!(diag2, "VBUS NOT PRESENT");
    }
    b.draw_text_centered(205, 382, &SMALL, diag2.as_str(), gfx::rgb(80, 92, 110));

    draw_hints(b, &["PWR: BACK"]);
}

/// Shown briefly while WATCH switches the boot slot to XiaoZhi.
pub fn draw_starting(b: &mut Band) {
    b.clear(BG);
    b.fill_round_rect(161, 150, 88, 88, 26, ACCENT_BLUE);
    text_center_xy(b, 205, 194, &MEDIUM, "X", ICON_FG);
    b.draw_text_centered(205, 272, &MEDIUM, "XIAOZHI AI", FG);
    b.draw_text_centered(205, 332, &SMALL, "SWITCHING BOOT SLOT...", MUTED);
}
