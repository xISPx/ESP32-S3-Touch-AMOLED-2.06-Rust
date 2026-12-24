//! Debounced push-button with short/long press detection.

use embassy_time::{Duration, Instant};

pub const LONG_PRESS_MS: u64 = 700;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BtnEvent {
    /// Released after a short press (< LONG_PRESS_MS).
    Short,
    /// Fired once while held after LONG_PRESS_MS; release produces no Short.
    Long,
}

pub struct Button {
    /// Raw (not yet debounced) pressed state tracker.
    raw: bool,
    /// Debounced pressed state.
    stable: bool,
    cnt: u8,
    pressed_at: Option<Instant>,
    long_fired: bool,
}

impl Button {
    /// `initial_pressed` is the logical pressed state (active high).
    ///
    /// If the button is already held at boot (typical when waking from deep sleep
    /// by that button), this press is treated as already handled: neither its
    /// release nor the hold duration produce an event until the next press.
    pub fn new(initial_pressed: bool) -> Self {
        Self {
            raw: initial_pressed,
            stable: initial_pressed,
            cnt: 0,
            pressed_at: None,
            long_fired: initial_pressed,
        }
    }

    pub fn is_pressed(&self) -> bool {
        self.stable
    }

    /// Feed the current raw logical pressed level; returns an event on edges/timeout.
    pub fn update(&mut self, now_pressed: bool, now: Instant) -> Option<BtnEvent> {
        if now_pressed != self.raw {
            self.cnt += 1;
            if self.cnt >= 3 {
                self.raw = now_pressed;
                self.cnt = 0;
                self.stable = now_pressed;
                if now_pressed {
                    self.pressed_at = Some(now);
                    self.long_fired = false;
                } else {
                    self.pressed_at = None;
                    if !self.long_fired {
                        return Some(BtnEvent::Short);
                    }
                }
            }
        } else {
            self.cnt = 0;
        }

        if self.stable && !self.long_fired {
            if let Some(t) = self.pressed_at {
                if now - t >= Duration::from_millis(LONG_PRESS_MS) {
                    self.long_fired = true;
                    return Some(BtnEvent::Long);
                }
            }
        }
        None
    }
}
