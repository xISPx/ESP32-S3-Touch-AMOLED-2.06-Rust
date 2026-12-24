//! Minimal PCF85063A/ATL RTC driver (I2C 0x51), registers 0x04..0x0A (BCD).

use esp_hal::Blocking;
use esp_hal::i2c::master::I2c;

pub const PCF85063_ADDR: u8 = 0x51;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub weekday: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

fn bcd_to_dec(v: u8) -> u8 {
    (v >> 4) * 10 + (v & 0x0F)
}

fn dec_to_bcd(v: u8) -> u8 {
    ((v / 10) << 4) | (v % 10)
}

impl DateTime {
    pub fn from_regs(regs: &[u8; 7]) -> Self {
        Self {
            second: bcd_to_dec(regs[0] & 0x7F),
            minute: bcd_to_dec(regs[1] & 0x7F),
            hour: bcd_to_dec(regs[2] & 0x3F), // 24h mode
            day: bcd_to_dec(regs[3] & 0x3F),
            weekday: regs[4] & 0x07,
            month: bcd_to_dec(regs[5] & 0x1F),
            year: 2000 + bcd_to_dec(regs[6]) as u16,
        }
    }

    pub fn to_regs(&self) -> [u8; 7] {
        [
            dec_to_bcd(self.second),
            dec_to_bcd(self.minute),
            dec_to_bcd(self.hour),
            dec_to_bcd(self.day),
            self.weekday & 0x07,
            dec_to_bcd(self.month),
            dec_to_bcd((self.year % 100) as u8),
        ]
    }
}

/// Read date/time from PCF85063 (7 bytes starting at register 0x04).
pub fn read_datetime(i2c: &mut I2c<'_, Blocking>) -> Result<DateTime, esp_hal::i2c::master::Error> {
    let mut regs = [0u8; 7];
    i2c.write_read(PCF85063_ADDR, &[0x04], &mut regs)?;
    Ok(DateTime::from_regs(&regs))
}

/// Write date/time to PCF85063 (7 bytes starting at register 0x04).
pub fn write_datetime(i2c: &mut I2c<'_, Blocking>, dt: &DateTime) -> Result<(), esp_hal::i2c::master::Error> {
    let r = dt.to_regs();
    i2c.write(PCF85063_ADDR, &[0x04, r[0], r[1], r[2], r[3], r[4], r[5], r[6]])
}
