//! Runtime state for watch faces, launcher apps, stopwatch, timer and alarm.

use embassy_time::{Duration, Instant};

// Indices into `ui::MENU`.
pub const APP_FACES: usize = 0;
pub const APP_XIAOZHI: usize = 1;
pub const APP_STOPWATCH: usize = 2;
pub const APP_TIMER: usize = 3;
pub const APP_ALARM: usize = 4;
pub const APP_STEPS: usize = 5;
pub const APP_SETTINGS: usize = 6;
pub const APP_BATTERY: usize = 7;

pub const BRIGHTNESS_LEVELS: [u8; 6] = [15, 30, 45, 65, 85, 100];
pub const TIMER_PRESETS_MIN: [u8; 7] = [1, 3, 5, 10, 15, 30, 60];

#[derive(Clone, Copy)]
pub struct Stats {
    pub battery_pct: i16, // -1 = unknown / no battery
    pub charging: bool,
    pub vbus_in: bool,
    pub battery_mv: u16,
    pub vbus_mv: u16,
    pub system_mv: u16,
    pub steps: u32,
}

impl Stats {
    pub const fn new() -> Self {
        Self {
            battery_pct: -1,
            charging: false,
            vbus_in: false,
            battery_mv: 0,
            vbus_mv: 0,
            system_mv: 0,
            steps: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct StopwatchState {
    running: bool,
    start: Instant,
    accum_ms: u64,
}

impl StopwatchState {
    pub const fn new() -> Self {
        Self {
            running: false,
            start: Instant::from_ticks(0),
            accum_ms: 0,
        }
    }

    pub fn running(&self) -> bool {
        self.running
    }

    pub fn elapsed_ms(&self) -> u64 {
        if self.running {
            self.accum_ms + (Instant::now() - self.start).as_millis()
        } else {
            self.accum_ms
        }
    }

    pub fn toggle(&mut self) {
        if self.running {
            self.accum_ms = self.elapsed_ms();
            self.running = false;
        } else {
            self.start = Instant::now();
            self.running = true;
        }
    }

    pub fn reset(&mut self) {
        self.running = false;
        self.accum_ms = 0;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerPhase {
    Idle,
    Running,
    Paused,
    Done,
}

#[derive(Clone, Copy)]
pub struct TimerState {
    pub preset_idx: usize,
    pub phase: TimerPhase,
    pub remaining_ms: u32,
    deadline: Instant,
}

impl TimerState {
    pub const fn new() -> Self {
        Self {
            preset_idx: 0,
            phase: TimerPhase::Idle,
            remaining_ms: 60_000,
            deadline: Instant::from_ticks(0),
        }
    }

    pub fn preset_min(&self) -> u8 {
        TIMER_PRESETS_MIN[self.preset_idx]
    }

    pub fn preset_ms(&self) -> u32 {
        self.preset_min() as u32 * 60_000
    }

    pub fn next_preset(&mut self) {
        if self.phase == TimerPhase::Idle {
            self.preset_idx = (self.preset_idx + 1) % TIMER_PRESETS_MIN.len();
            self.remaining_ms = self.preset_ms();
        }
    }

    pub fn remaining_now_ms(&self) -> u32 {
        match self.phase {
            TimerPhase::Running => {
                let now = Instant::now();
                if now >= self.deadline {
                    0
                } else {
                    (self.deadline - now).as_millis() as u32
                }
            }
            _ => self.remaining_ms,
        }
    }

    /// Start from Idle/Paused, or pause when Running. No-op when Done.
    pub fn toggle(&mut self) {
        match self.phase {
            TimerPhase::Running => {
                self.remaining_ms = self.remaining_now_ms().max(1);
                self.phase = TimerPhase::Paused;
            }
            TimerPhase::Idle | TimerPhase::Paused => {
                let ms = self.remaining_ms.max(1000);
                self.deadline = Instant::now() + Duration::from_millis(ms as u64);
                self.phase = TimerPhase::Running;
            }
            TimerPhase::Done => {}
        }
    }

    pub fn reset(&mut self) {
        self.phase = TimerPhase::Idle;
        self.remaining_ms = self.preset_ms();
    }

    /// Returns true on the Running -> Done transition.
    pub fn poll(&mut self) -> bool {
        if self.phase == TimerPhase::Running && Instant::now() >= self.deadline {
            self.phase = TimerPhase::Done;
            self.remaining_ms = 0;
            true
        } else {
            false
        }
    }
}

#[derive(Clone, Copy)]
pub struct AlarmState {
    pub hour: u8,
    pub minute: u8,
    pub enabled: bool,
}

impl AlarmState {
    pub const fn new() -> Self {
        Self {
            hour: 7,
            minute: 0,
            enabled: false,
        }
    }

    pub fn next_hour(&mut self) {
        self.hour = (self.hour + 1) % 24;
    }

    pub fn next_minute(&mut self) {
        self.minute = (self.minute + 1) % 60;
    }
}

pub struct WatchState {
    pub face: usize,
    pub brightness_idx: usize,
    pub stats: Stats,
    pub stopwatch: StopwatchState,
    pub timer: TimerState,
    pub alarm: AlarmState,
    /// Re-arms once the current time no longer matches the alarm minute.
    pub alarm_armed: bool,
    pub alarm_ringing: bool,
    /// When the current alarm/timer ring started (for vibration pattern).
    pub ring_started: Option<Instant>,
}

impl WatchState {
    pub fn new() -> Self {
        Self {
            face: 0,
            brightness_idx: 2, // 45%
            stats: Stats::new(),
            stopwatch: StopwatchState::new(),
            timer: TimerState::new(),
            alarm: AlarmState::new(),
            alarm_armed: true,
            alarm_ringing: false,
            ring_started: None,
        }
    }

    pub fn brightness_pct(&self) -> u8 {
        BRIGHTNESS_LEVELS[self.brightness_idx % BRIGHTNESS_LEVELS.len()]
    }

    pub fn next_brightness(&mut self) -> u8 {
        self.brightness_idx = (self.brightness_idx + 1) % BRIGHTNESS_LEVELS.len();
        self.brightness_pct()
    }

    pub fn is_ringing(&self) -> bool {
        self.alarm_ringing || self.timer.phase == TimerPhase::Done
    }
}
