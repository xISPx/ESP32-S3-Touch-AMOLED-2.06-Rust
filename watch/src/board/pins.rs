//! Board GPIO map for ESP32-S3-Touch-AMOLED-2.06 (single source of truth).
#![allow(dead_code)]

// Shared I2C bus
pub const I2C_SCL: u8 = 14;
pub const I2C_SDA: u8 = 15;

// Buttons
pub const BOOT_BUTTON: u8 = 0; // active low
pub const PWR_BUTTON: u8 = 10; // active high

// AMOLED CO5300 QSPI
pub const LCD_SDIO0: u8 = 4;
pub const LCD_SDIO1: u8 = 5;
pub const LCD_SDIO2: u8 = 6;
pub const LCD_SDIO3: u8 = 7;
pub const LCD_RESET: u8 = 8;
pub const LCD_SCLK: u8 = 11;
pub const LCD_CS: u8 = 12;
pub const LCD_TE: u8 = 13;

// Touch FT3168
pub const TP_INT: u8 = 38;
pub const TP_RESET: u8 = 9;

// IMU QMI8658C
pub const QMI_INT1: u8 = 21;

// RTC PCF85063A
pub const RTC_INT: u8 = 39;

// Audio (ES8311 / ES7210 / NS4150B)
pub const I2S_MCLK: u8 = 16;
pub const I2S_DSDIN: u8 = 40;
pub const I2S_SCLK: u8 = 41;
pub const I2S_ASDOUT: u8 = 42;
pub const I2S_LRCK: u8 = 45;
pub const PA_CTRL: u8 = 46;

// TF card (SDMMC 1-bit)
pub const SD_CMD: u8 = 1;
pub const SD_CLK: u8 = 2;
pub const SD_D0: u8 = 3;
pub const SD_CS: u8 = 17;

// Vibration motor (from schematic V1.0)
pub const MOTOR: u8 = 18;

// Native USB
pub const USB_DN: u8 = 19;
pub const USB_DP: u8 = 20;

// UART0 debug pads
pub const U0TXD: u8 = 43;
pub const U0RXD: u8 = 44;
