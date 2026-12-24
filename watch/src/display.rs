//! Minimal CO5300 AMOLED driver over QSPI (esp-hal SPI master, blocking).
//!
//! Protocol (verified against Waveshare BSP + Arduino_GFX Arduino_CO5300):
//! - register write: 1-line cmd 0x02, 24-bit address = reg << 8, data 1-line (0x02/c1 reg/data)
//! - pixel write: 1-line cmd 0x32, 24-bit address 0x003C00, data 4-line (QUAD)
//! - visible window: columns 22..=431, rows 0..=501 (410x502)

use esp_hal::Blocking;
use esp_hal::delay::Delay;
use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::spi::master::{Address, Command, Config as SpiConfig, DataMode, Spi};
use esp_hal::spi::Mode;
use esp_hal::time::Rate;

use crate::gfx::{Band, BAND_BUF_LEN, BAND_ROWS};

pub const LCD_W: usize = 410;
pub const LCD_H: usize = 502;
pub const COL_OFFSET: u16 = 22;

pub type SpiError = esp_hal::spi::Error;

fn cmd(spi: &mut Spi<'_, Blocking>, reg: u8, data: &[u8]) -> Result<(), SpiError> {
    spi.half_duplex_write(
        DataMode::Single,
        Command::_8Bit(0x02, DataMode::Single),
        Address::_24Bit((reg as u32) << 8, DataMode::Single),
        0,
        data,
    )
}

fn write_pixels(spi: &mut Spi<'_, Blocking>, data: &[u8]) -> Result<(), SpiError> {
    spi.half_duplex_write(
        DataMode::Quad,
        Command::_8Bit(0x32, DataMode::Single),
        Address::_24Bit(0x003C00, DataMode::Single),
        0,
        data,
    )
}

fn set_window(
    spi: &mut Spi<'_, Blocking>,
    x: u16,
    y: u16,
    w: u16,
    h: u16,
) -> Result<(), SpiError> {
    let xs = x + COL_OFFSET;
    let xe = x + w - 1 + COL_OFFSET;
    let ys = y;
    let ye = y + h - 1;
    cmd(spi, 0x2A, &[(xs >> 8) as u8, xs as u8, (xe >> 8) as u8, xe as u8])?;
    cmd(spi, 0x2B, &[(ys >> 8) as u8, ys as u8, (ye >> 8) as u8, ye as u8])?;
    cmd(spi, 0x2C, &[])?;
    Ok(())
}

pub fn init(
    spi: &mut Spi<'_, Blocking>,
    rst: &mut Output<'_>,
    delay: &mut Delay,
) -> Result<(), SpiError> {
    // Hardware reset: high -> low 200 ms -> high 200 ms.
    rst.set_high();
    delay.delay_millis(10);
    rst.set_low();
    delay.delay_millis(200);
    rst.set_high();
    delay.delay_millis(200);

    // Panel init (CO5300 / SH8601-compatible, 16-bit RGB565).
    cmd(spi, 0x11, &[])?; // Sleep Out
    delay.delay_millis(120);
    cmd(spi, 0xFE, &[0x00])?;
    cmd(spi, 0xC4, &[0x80])?;
    cmd(spi, 0x3A, &[0x55])?; // Interface pixel format: 16 bpp
    cmd(spi, 0x53, &[0x20])?;
    cmd(spi, 0x63, &[0xFF])?;
    cmd(spi, 0x36, &[0x00])?; // MADCTL: RGB, no flip
    cmd(spi, 0x58, &[0x00])?;
    cmd(spi, 0x51, &[0x00])?; // brightness off until first frame
    cmd(spi, 0x29, &[])?; // Display On
    delay.delay_millis(10);
    Ok(())
}

pub fn set_brightness(spi: &mut Spi<'_, Blocking>, percent: u8) -> Result<(), SpiError> {
    let val = ((percent.min(100) as u16 * 255) / 100) as u8;
    cmd(spi, 0x51, &[val])
}

/// Draw vertical RGB565 color bars over the whole 410x502 panel in 4-row bands.
pub fn draw_color_bars(
    spi: &mut Spi<'_, Blocking>,
    buf: &mut [u8],
) -> Result<(), SpiError> {
    const BAND: usize = 4;
    debug_assert!(buf.len() >= LCD_W * BAND * 2);

    let colors: [u16; 8] = [
        0xF800, // red
        0x07E0, // green
        0x001F, // blue
        0xFFE0, // yellow
        0x07FF, // cyan
        0xF81F, // magenta
        0xFFFF, // white
        0x8410, // gray
    ];

    let mut y = 0usize;
    while y < LCD_H {
        let rows = BAND.min(LCD_H - y);
        let len = LCD_W * rows * 2;
        for row in 0..rows {
            for x in 0..LCD_W {
                let c = colors[(x * colors.len()) / LCD_W];
                let idx = (row * LCD_W + x) * 2;
                // RGB565 big-endian on the wire.
                buf[idx] = (c >> 8) as u8;
                buf[idx + 1] = c as u8;
            }
        }
        set_window(spi, 0, y as u16, LCD_W as u16, rows as u16)?;
        write_pixels(spi, &buf[..len])?;
        y += rows;
    }
    Ok(())
}

pub fn init_spi(
    spi: esp_hal::peripherals::SPI2<'static>,
    sck: esp_hal::peripherals::GPIO11<'static>,
    cs: esp_hal::peripherals::GPIO12<'static>,
    sio0: esp_hal::peripherals::GPIO4<'static>,
    sio1: esp_hal::peripherals::GPIO5<'static>,
    sio2: esp_hal::peripherals::GPIO6<'static>,
    sio3: esp_hal::peripherals::GPIO7<'static>,
) -> Result<Spi<'static, Blocking>, esp_hal::spi::master::ConfigError> {
    let cfg = SpiConfig::default()
        .with_frequency(Rate::from_mhz(80))
        .with_mode(Mode::_0);
    let spi = Spi::new(spi, cfg)?
        .with_sck(sck)
        .with_cs(cs)
        .with_sio0(sio0)
        .with_sio1(sio1)
        .with_sio2(sio2)
        .with_sio3(sio3);
    Ok(spi)
}

pub fn make_reset_pin(rst: esp_hal::peripherals::GPIO8<'static>) -> Output<'static> {
    Output::new(rst, Level::High, OutputConfig::default())
}

/// Owned display: QSPI bus + one horizontal band buffer (RGB565, big-endian).
pub struct Screen<'a> {
    spi: Spi<'a, Blocking>,
    buf: [u8; BAND_BUF_LEN],
}

impl<'a> Screen<'a> {
    pub fn new(spi: Spi<'a, Blocking>) -> Self {
        Self {
            spi,
            buf: [0u8; BAND_BUF_LEN],
        }
    }

    pub fn init(&mut self, rst: &mut Output<'_>, delay: &mut Delay) -> Result<(), SpiError> {
        init(&mut self.spi, rst, delay)
    }

    pub fn set_brightness(&mut self, percent: u8) -> Result<(), SpiError> {
        set_brightness(&mut self.spi, percent)
    }

    /// Render a full frame: the closure is called once per band (16 rows),
    /// with a pre-cleared black band buffer, then that band is pushed to the panel.
    pub fn render<F>(&mut self, mut draw: F) -> Result<(), SpiError>
    where
        F: FnMut(&mut Band<'_>),
    {
        let mut y = 0usize;
        while y < LCD_H {
            let rows = BAND_ROWS.min(LCD_H - y);
            let len = LCD_W * rows * 2;
            {
                let mut band = Band::new(&mut self.buf[..len], y as i32, rows as i32);
                band.clear(0);
                draw(&mut band);
            }
            set_window(&mut self.spi, 0, y as u16, LCD_W as u16, rows as u16)?;
            write_pixels(&mut self.spi, &self.buf[..len])?;
            y += rows;
        }
        Ok(())
    }
}
