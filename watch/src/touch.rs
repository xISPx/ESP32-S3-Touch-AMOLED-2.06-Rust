//! FT3168 / FT5x06-compatible capacitive touch driver + gesture recognizer.
//!
//! I2C 0x38: reg 0x02 = TD_STATUS (low nibble = touch count), touch data at
//! 0x03: XH/XL, YH/YL, weight, misc. XH bits 7:6 = event flag (0 down,
//! 1 up, 2 contact); X/Y are 12-bit.

use embassy_time::{Duration, Instant};
use esp_hal::Blocking;
use esp_hal::delay::Delay;
use esp_hal::gpio::Output;
use esp_hal::i2c::master::{Error, I2c};

pub const FT_ADDR: u8 = 0x38;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: u16,
    pub y: u16,
}

/// Hardware reset pulse (active low on TP_RESET GPIO9) and probe.
pub fn init(i2c: &mut I2c<'_, Blocking>, rst: &mut Output<'_>, delay: &mut Delay) -> Result<(), Error> {
    rst.set_low();
    delay.delay_millis(20);
    rst.set_high();
    delay.delay_millis(100);
    // Probe TD_STATUS.
    let mut buf = [0u8; 1];
    i2c.write_read(FT_ADDR, &[0x02], &mut buf)?;
    Ok(())
}

/// Read the first active touch point (None if no finger / release event).
pub fn read(i2c: &mut I2c<'_, Blocking>) -> Result<Option<Point>, Error> {
    let mut status = [0u8; 1];
    i2c.write_read(FT_ADDR, &[0x02], &mut status)?;
    let n = status[0] & 0x0F;
    if n == 0 {
        return Ok(None);
    }
    let mut data = [0u8; 6];
    i2c.write_read(FT_ADDR, &[0x03], &mut data)?;
    let event = (data[0] >> 6) & 0x03;
    if event == 1 {
        // Finger up event.
        return Ok(None);
    }
    let x = (((data[0] & 0x0F) as u16) << 8) | data[1] as u16;
    let y = (((data[2] & 0x0F) as u16) << 8) | data[3] as u16;
    Ok(Some(Point { x, y }))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Tap(u16, u16),
    LongPress(u16, u16),
    SwipeLeft,
    SwipeRight,
    SwipeUp,
    SwipeDown,
}

const TAP_SLOP: i32 = 40;
const LONG_PRESS_MS: u64 = 650;

pub struct TouchTracker {
    active: bool,
    x0: i32,
    y0: i32,
    last_x: i32,
    last_y: i32,
    started: Instant,
    long_sent: bool,
}

impl TouchTracker {
    pub const fn new() -> Self {
        Self {
            active: false,
            x0: 0,
            y0: 0,
            last_x: 0,
            last_y: 0,
            started: Instant::from_ticks(0),
            long_sent: false,
        }
    }

    /// Feed the current touch point; emits gestures on release (or long press while held).
    pub fn update(&mut self, now: Instant, point: Option<Point>) -> Option<Gesture> {
        match point {
            Some(p) => {
                let x = p.x as i32;
                let y = p.y as i32;
                if !self.active {
                    self.active = true;
                    self.x0 = x;
                    self.y0 = y;
                    self.last_x = x;
                    self.last_y = y;
                    self.started = now;
                    self.long_sent = false;
                } else {
                    self.last_x = x;
                    self.last_y = y;
                    if !self.long_sent && now - self.started >= Duration::from_millis(LONG_PRESS_MS) {
                        let dx = (x - self.x0).abs();
                        let dy = (y - self.y0).abs();
                        if dx < TAP_SLOP && dy < TAP_SLOP {
                            self.long_sent = true;
                            return Some(Gesture::LongPress(self.x0 as u16, self.y0 as u16));
                        }
                    }
                }
                None
            }
            None => {
                if !self.active {
                    return None;
                }
                self.active = false;
                if self.long_sent {
                    return None;
                }
                let dx = self.last_x - self.x0;
                let dy = self.last_y - self.y0;
                let adx = dx.abs();
                let ady = dy.abs();
                if adx < TAP_SLOP && ady < TAP_SLOP {
                    Some(Gesture::Tap(self.x0 as u16, self.y0 as u16))
                } else if adx >= ady {
                    if dx > 0 {
                        Some(Gesture::SwipeRight)
                    } else {
                        Some(Gesture::SwipeLeft)
                    }
                } else if dy > 0 {
                    Some(Gesture::SwipeDown)
                } else {
                    Some(Gesture::SwipeUp)
                }
            }
        }
    }
}
