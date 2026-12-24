//! QMI8658C accelerometer driver (I2C 0x6B) used by the software pedometer.
//!
//! The on-chip pedometer engine did not produce events on this board/chip
//! revision, so steps are detected on the host from acceleration magnitude
//! (see `pedo.rs`). Only the accelerometer is enabled: ±4 g, 112.1 Hz.

use esp_hal::Blocking;
use esp_hal::delay::Delay;
use esp_hal::i2c::master::{Error, I2c};

pub const ADDR: u8 = 0x6B;

const REG_WHO_AM_I: u8 = 0x00;
const REG_CTRL1: u8 = 0x02;
const REG_CTRL2: u8 = 0x03;
const REG_CTRL7: u8 = 0x08;
const REG_RESET_RESULT: u8 = 0x4D;
const REG_RESET: u8 = 0x60;

const VAL_WHO_AM_I: u8 = 0x05;
const VAL_RESET: u8 = 0xB0;

// CTRL2: ±4 g (range 1 << 4) | 112.1 Hz (ODR 0x06)
const VAL_CTRL2: u8 = 0x16;
// CTRL7: accelerometer only (bit0), sync off
const VAL_CTRL7: u8 = 0x01;

#[derive(Debug)]
pub enum ImuError {
    I2c(Error),
    WrongChip(u8),
}

impl From<Error> for ImuError {
    fn from(e: Error) -> Self {
        ImuError::I2c(e)
    }
}

fn read_reg(i2c: &mut I2c<'_, Blocking>, reg: u8) -> Result<u8, ImuError> {
    let mut v = [0u8; 1];
    i2c.write_read(ADDR, &[reg], &mut v)?;
    Ok(v[0])
}

fn read_regs(i2c: &mut I2c<'_, Blocking>, reg: u8, out: &mut [u8]) -> Result<(), ImuError> {
    i2c.write_read(ADDR, &[reg], out)?;
    Ok(())
}

fn write_reg(i2c: &mut I2c<'_, Blocking>, reg: u8, val: u8) -> Result<(), ImuError> {
    i2c.write(ADDR, &[reg, val])?;
    Ok(())
}

/// Configure the accelerometer for step detection.
/// Returns `Ok(true)` if freshly reset/configured, `Ok(false)` if already configured.
pub fn init(i2c: &mut I2c<'_, Blocking>) -> Result<bool, ImuError> {
    let who = read_reg(i2c, REG_WHO_AM_I)?;
    if who != VAL_WHO_AM_I {
        return Err(ImuError::WrongChip(who));
    }

    let ctrl1 = read_reg(i2c, REG_CTRL1)?;
    let ctrl2 = read_reg(i2c, REG_CTRL2)?;
    let ctrl7 = read_reg(i2c, REG_CTRL7)?;
    if (ctrl1 & 0x40) != 0 && ctrl2 == VAL_CTRL2 && (ctrl7 & 0x07) == VAL_CTRL7 {
        return Ok(false);
    }

    let delay = Delay::new();
    write_reg(i2c, REG_RESET, VAL_RESET)?;
    delay.delay_millis(5);
    for _ in 0..50 {
        if read_reg(i2c, REG_RESET_RESULT).ok().map_or(false, |v| v & 0x80 != 0) {
            break;
        }
        delay.delay_millis(2);
    }

    // Register address auto-increment is required for multi-byte reads.
    let ctrl1 = read_reg(i2c, REG_CTRL1)?;
    write_reg(i2c, REG_CTRL1, ctrl1 | 0x40)?;
    write_reg(i2c, REG_CTRL2, VAL_CTRL2)?;
    write_reg(i2c, REG_CTRL7, VAL_CTRL7)?;
    Ok(true)
}

/// Read raw accelerometer X/Y/Z (little-endian 16-bit, ±4 g: 8192 LSB/g).
pub fn read_accel(i2c: &mut I2c<'_, Blocking>) -> Result<(i16, i16, i16), ImuError> {
    let mut b = [0u8; 6];
    read_regs(i2c, 0x35, &mut b)?;
    let x = i16::from_le_bytes([b[0], b[1]]);
    let y = i16::from_le_bytes([b[2], b[3]]);
    let z = i16::from_le_bytes([b[4], b[5]]);
    Ok((x, y, z))
}
