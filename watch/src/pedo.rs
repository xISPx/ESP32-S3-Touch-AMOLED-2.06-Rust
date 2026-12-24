//! Software pedometer based on QMI8658 accelerometer magnitude peaks.
//!
//! The on-chip QMI8658C pedometer engine did not emit events on this board, so
//! steps are detected from the acceleration magnitude `|a|` (orientation
//! independent): a slow low-pass tracks gravity, and a step is counted on each
//! peak above `TH_HIGH` that follows a trough below `TH_LOW`, with a refractory
//! interval between steps. The count is kept in RTC-backed persistent memory so
//! it survives deep sleep and resets.

use embassy_time::{Duration, Instant};
use esp_hal::Blocking;
use esp_hal::i2c::master::I2c;

use crate::imu;

const MAGIC: u32 = 0x5045_444F; // "PEDO"

#[esp_hal::ram(unstable(rtc_fast, persistent))]
static mut PEDO_MAGIC: u32 = 0;
#[esp_hal::ram(unstable(rtc_fast, persistent))]
static mut PEDO_STEPS: u32 = 0;

/// Accelerometer ±4 g scale: 8192 raw units per g.
const TH_HIGH: i32 = 1400; // ~0.17 g above gravity low-pass
const TH_LOW: i32 = 400; // ~0.05 g hysteresis
const MIN_STEP_MS: u64 = 280; // max ~3.5 steps/s
const WARMUP_SAMPLES: u32 = 20;

fn isqrt_u64(v: u64) -> u64 {
    if v == 0 {
        return 0;
    }
    let mut x = v;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + v / x) / 2;
    }
    x
}

pub struct SoftwarePedometer {
    gravity_lp: i32,
    armed: bool,
    samples: u32,
    last_sample: Instant,
    last_step: Instant,
    steps: u32,
}

impl SoftwarePedometer {
    pub fn new() -> Self {
        let (magic, steps) = unsafe { (PEDO_MAGIC, PEDO_STEPS) };
        let steps = if magic == MAGIC {
            steps
        } else {
            unsafe {
                PEDO_MAGIC = MAGIC;
                PEDO_STEPS = 0;
            }
            0
        };
        Self {
            gravity_lp: 0,
            armed: false,
            samples: 0,
            last_sample: Instant::from_ticks(0),
            last_step: Instant::from_ticks(0),
            steps,
        }
    }

    pub fn steps(&self) -> u32 {
        self.steps
    }

    pub fn reset(&mut self) {
        self.steps = 0;
        self.save();
    }

    fn save(&self) {
        unsafe {
            PEDO_MAGIC = MAGIC;
            PEDO_STEPS = self.steps;
        }
    }

    /// Sample the accelerometer and update the step counter.
    /// Returns `true` when a new step has just been counted.
    pub fn update(&mut self, i2c: &mut I2c<'_, Blocking>, now: Instant) -> bool {
        if self.last_sample.as_ticks() != 0
            && now - self.last_sample < Duration::from_millis(18)
        {
            return false;
        }
        self.last_sample = now;

        let Ok((x, y, z)) = imu::read_accel(i2c) else {
            return false;
        };
        let (x, y, z) = (x as i64, y as i64, z as i64);
        let mag = isqrt_u64((x * x + y * y + z * z) as u64) as i32;

        if self.samples < WARMUP_SAMPLES {
            if self.samples == 0 {
                self.gravity_lp = mag;
            } else {
                self.gravity_lp += (mag - self.gravity_lp) / 4;
            }
            self.samples += 1;
            return false;
        }

        // Slow gravity tracking (alpha = 1/16).
        self.gravity_lp += (mag - self.gravity_lp) >> 4;
        let sig = mag - self.gravity_lp;

        if sig < TH_LOW {
            self.armed = true;
        }
        if self.armed && sig > TH_HIGH {
            if self.last_step.as_ticks() == 0
                || now - self.last_step >= Duration::from_millis(MIN_STEP_MS)
            {
                self.armed = false;
                self.last_step = now;
                self.steps = self.steps.saturating_add(1);
                self.save();
                return true;
            }
        }
        false
    }
}
