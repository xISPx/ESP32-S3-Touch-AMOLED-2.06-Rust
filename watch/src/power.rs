//! Minimal AXP2101 PMU telemetry over the shared I2C bus (address 0x34).
//!
//! Register map (XPowersLib AXP2101):
//! - 0x00 STATUS1: bit3 = battery connected, bit5 = VBUS good
//! - 0x01 STATUS2: bits 7:5 = charge state (1 charging, 2 discharging, 0 standby),
//!   bit3 = VBUS in (active low with VBUS good)
//! - 0x30 ADC channel control: bit0 batt, bit1 TS, bit2 VBUS, bit3 system
//! - 0x34/0x35 battery voltage (5+8 bits, mV)
//! - 0x38/0x39 VBUS voltage (6+8 bits, mV)
//! - 0x3A/0x3B system voltage (6+8 bits, mV)
//! - 0xA4 battery percent (0..100)

use esp_hal::Blocking;
use esp_hal::i2c::master::{Error, I2c};

pub const AXP_ADDR: u8 = 0x34;

const REG_STATUS1: u8 = 0x00;
const REG_STATUS2: u8 = 0x01;
const REG_ADC_CTRL: u8 = 0x30;
const REG_BATT_H: u8 = 0x34;
const REG_BATT_L: u8 = 0x35;
const REG_VBUS_H: u8 = 0x38;
const REG_VBUS_L: u8 = 0x39;
const REG_SYS_H: u8 = 0x3A;
const REG_SYS_L: u8 = 0x3B;
const REG_BATT_PCT: u8 = 0xA4;

fn read_reg(i2c: &mut I2c<'_, Blocking>, reg: u8) -> Result<u8, Error> {
    let mut v = [0u8; 1];
    i2c.write_read(AXP_ADDR, &[reg], &mut v)?;
    Ok(v[0])
}

fn write_reg(i2c: &mut I2c<'_, Blocking>, reg: u8, val: u8) -> Result<(), Error> {
    i2c.write(AXP_ADDR, &[reg, val])
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PowerStatus {
    pub battery_present: bool,
    pub vbus_in: bool,
    pub charging: bool,
    pub percent: i16,
    pub battery_mv: u16,
    pub vbus_mv: u16,
    pub system_mv: u16,
}

/// Enable battery/VBUS/system ADC channels (and keep TS pin measurement off).
pub fn init(i2c: &mut I2c<'_, Blocking>) -> Result<(), Error> {
    let ctrl = read_reg(i2c, REG_ADC_CTRL)?;
    let new = (ctrl | 0b0000_1101) & !0b0000_0010;
    write_reg(i2c, REG_ADC_CTRL, new)
}

pub fn read_status(i2c: &mut I2c<'_, Blocking>) -> Result<PowerStatus, Error> {
    let st1 = read_reg(i2c, REG_STATUS1)?;
    let st2 = read_reg(i2c, REG_STATUS2)?;
    let bh = read_reg(i2c, REG_BATT_H)?;
    let bl = read_reg(i2c, REG_BATT_L)?;
    let vh = read_reg(i2c, REG_VBUS_H)?;
    let vl = read_reg(i2c, REG_VBUS_L)?;
    let sh = read_reg(i2c, REG_SYS_H)?;
    let sl = read_reg(i2c, REG_SYS_L)?;
    let pct = read_reg(i2c, REG_BATT_PCT)?;

    let battery_present = (st1 & 0x08) != 0;
    let vbus_good = (st1 & 0x20) != 0;
    let vbus_in = vbus_good && (st2 & 0x08) == 0;
    let charging = ((st2 >> 5) & 0x07) == 0x01;

    Ok(PowerStatus {
        battery_present,
        vbus_in,
        charging,
        percent: if battery_present { pct as i16 } else { -1 },
        battery_mv: (((bh & 0x1F) as u16) << 8) | bl as u16,
        vbus_mv: (((vh & 0x3F) as u16) << 8) | vl as u16,
        system_mv: (((sh & 0x3F) as u16) << 8) | sl as u16,
    })
}
