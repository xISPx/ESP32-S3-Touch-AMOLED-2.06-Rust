//! Persistent settings stored in the `selector` partition (0x720000, 64 KiB).
//!
//! 32-byte record in the first sector: 7 words of data + CRC32 of those words.

use esp_hal::Blocking;
use esp_hal::flash::Flash;

pub const SELECTOR_START: u32 = 0x720000;
pub const SELECTOR_END: u32 = 0x721000;
/// Second sector of `selector`: active XiaoZhi OTA slot saved by the patched XiaoZhi on exit.
pub const SELECTOR_SLOT: u32 = 0x721000;

const MAGIC: u32 = 0x5753_5431; // "WST1" little-endian
const VERSION: u32 = 1;
const XIAOZHI_MAGIC: u32 = 0x585A_4C54; // "XZLT" little-endian

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub face: usize,
    pub brightness_idx: usize,
    pub alarm_hour: u8,
    pub alarm_minute: u8,
    pub alarm_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            face: 0,
            brightness_idx: 2, // 45%
            alarm_hour: 7,
            alarm_minute: 0,
            alarm_enabled: false,
        }
    }
}

fn crc_words(words: &[u32]) -> u32 {
    let mut crc = 0u32;
    for w in words {
        for b in w.to_le_bytes() {
            crc ^= b as u32;
            for _ in 0..8 {
                crc = if (crc & 1) != 0 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
    }
    crc ^ 0xFFFF_FFFF
}

pub fn load(flash: &mut Flash<'_, Blocking>) -> Option<Settings> {
    let mut words = [0u32; 8];
    flash.read(SELECTOR_START, &mut words).ok()?;
    if words[0] != MAGIC || words[1] != VERSION {
        return None;
    }
    if crc_words(&words[..7]) != words[7] {
        return None;
    }
    let face = words[2] as usize;
    let brightness_idx = words[3] as usize;
    let hour = words[4];
    let minute = words[5];
    let enabled = words[6];
    if face >= crate::ui::FACE_COUNT
        || brightness_idx >= crate::apps::BRIGHTNESS_LEVELS.len()
        || hour >= 24
        || minute >= 60
        || enabled > 1
    {
        return None;
    }
    Some(Settings {
        face,
        brightness_idx,
        alarm_hour: hour as u8,
        alarm_minute: minute as u8,
        alarm_enabled: enabled != 0,
    })
}

/// Read the XiaoZhi OTA slot (0 = ota_0, 1 = ota_1) saved by patched XiaoZhi.
/// Falls back to slot 0 if the record is absent/invalid.
pub fn load_xiaozhi_slot(flash: &mut Flash<'_, Blocking>) -> u8 {
    let mut words = [0u32; 2];
    if flash.read(SELECTOR_SLOT, &mut words).is_ok()
        && words[0] == XIAOZHI_MAGIC
        && words[1] <= 1
    {
        words[1] as u8
    } else {
        0
    }
}

pub fn save(flash: &mut Flash<'_, Blocking>, s: &Settings) -> Result<(), esp_hal::flash::Error> {
    let mut words = [0u32; 8];
    words[0] = MAGIC;
    words[1] = VERSION;
    words[2] = s.face as u32;
    words[3] = s.brightness_idx as u32;
    words[4] = s.alarm_hour as u32;
    words[5] = s.alarm_minute as u32;
    words[6] = if s.alarm_enabled { 1 } else { 0 };
    words[7] = crc_words(&words[..7]);
    unsafe {
        flash.erase(SELECTOR_START, SELECTOR_END)?;
        flash.write(SELECTOR_START, &words)?;
    }
    Ok(())
}
