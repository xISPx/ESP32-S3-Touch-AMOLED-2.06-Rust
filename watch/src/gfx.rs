//! Minimal 2D graphics primitives drawn into horizontal bands of the panel.
//!
//! The panel is rendered as `BAND_ROWS`-high strips; every strip is cleared,
//! drawn into a small RGB565 buffer and pushed over QSPI. All coordinates are
//! absolute panel pixels (0..410, 0..502); primitives clip themselves.

use crate::display::LCD_W;
use crate::fonts::{Font, Glyph};

pub const BAND_ROWS: usize = 16;
/// Bytes needed for one band (RGB565, big-endian on the wire).
pub const BAND_BUF_LEN: usize = LCD_W * BAND_ROWS * 2;

pub type Color = u16;

pub const BLACK: Color = 0x0000;
pub const WHITE: Color = 0xFFFF;
pub const GRAY: Color = 0x8410;
pub const DARK_GRAY: Color = 0x4208;
pub const RED: Color = 0xF800;
pub const GREEN: Color = 0x07E0;
pub const BLUE: Color = 0x001F;
pub const YELLOW: Color = 0xFFE0;
pub const CYAN: Color = 0x07FF;
pub const MAGENTA: Color = 0xF81F;
pub const ORANGE: Color = 0xFD20;

pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    (((r as u16) & 0xF8) << 8) | (((g as u16) & 0xFC) << 3) | ((b as u16) >> 3)
}

/// Mix two RGB565 colors: `a=0` -> `bg`, `a=255` -> `fg`.
#[inline]
fn blend565(bg: Color, fg: Color, a: u32) -> Color {
    let ia = 255 - a;
    let r = (((fg >> 11) & 0x1F) as u32 * a + ((bg >> 11) & 0x1F) as u32 * ia + 127) / 255;
    let g = (((fg >> 5) & 0x3F) as u32 * a + ((bg >> 5) & 0x3F) as u32 * ia + 127) / 255;
    let b = ((fg & 0x1F) as u32 * a + (bg & 0x1F) as u32 * ia + 127) / 255;
    ((r as Color) << 11) | ((g as Color) << 5) | b as Color
}

#[inline]
fn isqrt(v: i32) -> i32 {
    if v <= 0 {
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

pub struct Band<'a> {
    buf: &'a mut [u8],
    y0: i32,
    rows: i32,
}

impl<'a> Band<'a> {
    pub fn new(buf: &'a mut [u8], y0: i32, rows: i32) -> Self {
        Self { buf, y0, rows }
    }

    pub fn rows(&self) -> i32 {
        self.rows
    }

    #[inline]
    fn in_band(&self, y: i32) -> bool {
        y >= self.y0 && y < self.y0 + self.rows
    }

    #[inline]
    fn index(&self, x: i32, y: i32) -> usize {
        ((y - self.y0) as usize * LCD_W + x as usize) * 2
    }

    #[inline]
    pub fn set_pixel(&mut self, x: i32, y: i32, color: Color) {
        if x < 0 || x >= LCD_W as i32 || !self.in_band(y) {
            return;
        }
        let i = self.index(x, y);
        self.buf[i] = (color >> 8) as u8;
        self.buf[i + 1] = color as u8;
    }

    #[inline]
    fn get_pixel(&self, x: i32, y: i32) -> Color {
        let i = self.index(x, y);
        ((self.buf[i] as u16) << 8) | self.buf[i + 1] as u16
    }

    #[inline]
    pub fn blend_pixel(&mut self, x: i32, y: i32, color: Color, alpha: u8) {
        if alpha == 0 || x < 0 || x >= LCD_W as i32 || !self.in_band(y) {
            return;
        }
        if alpha == 255 {
            self.set_pixel(x, y, color);
            return;
        }
        let bg = self.get_pixel(x, y);
        let c = blend565(bg, color, alpha as u32);
        self.set_pixel(x, y, c);
    }

    pub fn clear(&mut self, color: Color) {
        let hi = (color >> 8) as u8;
        let lo = color as u8;
        for px in self.buf.chunks_exact_mut(2) {
            px[0] = hi;
            px[1] = lo;
        }
    }

    fn fill_span(&mut self, x0: i32, x1_incl: i32, y: i32, color: Color) {
        if !self.in_band(y) {
            return;
        }
        let xa = x0.clamp(0, LCD_W as i32 - 1);
        let xb = x1_incl.clamp(0, LCD_W as i32 - 1);
        if xa > xb {
            return;
        }
        let hi = (color >> 8) as u8;
        let lo = color as u8;
        let start = self.index(xa, y);
        let end = self.index(xb, y) + 2;
        for px in self.buf[start..end].chunks_exact_mut(2) {
            px[0] = hi;
            px[1] = lo;
        }
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        if w <= 0 || h <= 0 {
            return;
        }
        let y_lo = y.max(self.y0);
        let y_hi = (y + h).min(self.y0 + self.rows);
        if y_lo >= y_hi {
            return;
        }
        for yy in y_lo..y_hi {
            self.fill_span(x, x + w - 1, yy, color);
        }
    }

    pub fn fill_round_rect(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        r: i32,
        color: Color,
    ) {
        if w <= 0 || h <= 0 {
            return;
        }
        let rr = r.min(w / 2).min(h / 2).max(0);
        if rr == 0 {
            self.fill_rect(x, y, w, h, color);
            return;
        }
        let y_lo = y.max(self.y0);
        let y_hi = (y + h).min(self.y0 + self.rows);
        for yy in y_lo..y_hi {
            let s = yy - y;
            let inset = if s < rr {
                let q = rr - 1 - s;
                rr - isqrt(rr * rr - q * q)
            } else if s >= h - rr {
                let q = s - (h - rr);
                rr - isqrt(rr * rr - q * q)
            } else {
                0
            };
            self.fill_span(x + inset, x + w - 1 - inset, yy, color);
        }
    }

    pub fn fill_circle(&mut self, cx: i32, cy: i32, r: i32, color: Color) {
        if r < 0 {
            return;
        }
        let y_lo = (cy - r).max(self.y0);
        let y_hi = (cy + r).min(self.y0 + self.rows - 1);
        for yy in y_lo..=y_hi {
            let dy = yy - cy;
            let dx = isqrt(r * r - dy * dy);
            self.fill_span(cx - dx, cx + dx, yy, color);
        }
    }

    /// Circular ring centered at (cx, cy) with outer radius `r` and stroke width `t`.
    pub fn stroke_circle(&mut self, cx: i32, cy: i32, r: i32, t: i32, color: Color) {
        if r <= 0 || t <= 0 {
            return;
        }
        let r_out = r;
        let r_in = (r - t).max(0);
        let r_out2 = r_out * r_out;
        let r_in2 = r_in * r_in;
        let y_lo = (cy - r_out).max(self.y0);
        let y_hi = (cy + r_out).min(self.y0 + self.rows - 1);
        let x_lo = (cx - r_out).max(0);
        let x_hi = (cx + r_out).min(LCD_W as i32 - 1);
        for yy in y_lo..=y_hi {
            let dy = yy - cy;
            for xx in x_lo..=x_hi {
                let dx = xx - cx;
                let d2 = dx * dx + dy * dy;
                if d2 <= r_out2 && d2 > r_in2 {
                    self.set_pixel(xx, yy, color);
                }
            }
        }
    }

    /// Thick line segment; thickness `t` in pixels (stamps discs along Bresenham path).
    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, t: i32, color: Color) {
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let mut x = x0;
        let mut y = y0;
        let rad = (t.max(1) - 1) / 2;
        loop {
            if rad == 0 {
                self.set_pixel(x, y, color);
            } else {
                self.fill_circle(x, y, rad, color);
            }
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    fn draw_glyph(&mut self, gx: i32, gy: i32, g: &Glyph, data: &[u8], color: Color) {
        if g.w == 0 || g.h == 0 {
            return;
        }
        let w = g.w as i32;
        let h = g.h as i32;
        // Early reject if the glyph box does not touch this band.
        if gy + h <= self.y0 || gy >= self.y0 + self.rows {
            return;
        }
        // Clip glyph to band and panel horizontally before iterating pixels.
        let y_start = (self.y0 - gy).max(0);
        let y_end = ((self.y0 + self.rows) - gy).min(h);
        let x_start = (-gx).max(0);
        let x_end = (LCD_W as i32 - gx).min(w);
        if y_start >= y_end || x_start >= x_end {
            return;
        }
        let wu = g.w as usize;
        let base = g.off as usize;
        for row in y_start..y_end {
            let gy_row = gy + row;
            if !self.in_band(gy_row) {
                continue;
            }
            let src_row = base + row as usize * wu;
            for col in x_start..x_end {
                let a = data[src_row + col as usize];
                if a != 0 {
                    self.blend_pixel(gx + col, gy_row, color, a);
                }
            }
        }
    }

    /// Draw `text` with the pen starting at `x`, line-box top at `y_top`.
    /// Returns the x coordinate after the last glyph.
    pub fn draw_text(&mut self, x: i32, y_top: i32, font: &Font, text: &str, color: Color) -> i32 {
        let mut pen = x;
        for ch in text.bytes() {
            match font.glyph(ch) {
                Some(g) => {
                    self.draw_glyph(
                        pen + g.xoff as i32,
                        y_top + g.yoff as i32,
                        g,
                        font.data,
                        color,
                    );
                    pen += g.adv as i32;
                }
                None => pen += font.ascent as i32 / 3,
            }
        }
        pen
    }

    pub fn draw_text_centered(
        &mut self,
        cx: i32,
        y_top: i32,
        font: &Font,
        text: &str,
        color: Color,
    ) {
        let w = text_width(font, text);
        self.draw_text(cx - w / 2, y_top, font, text, color);
    }

    pub fn draw_text_right(
        &mut self,
        x_right: i32,
        y_top: i32,
        font: &Font,
        text: &str,
        color: Color,
    ) {
        let w = text_width(font, text);
        self.draw_text(x_right - w, y_top, font, text, color);
    }
}

pub fn text_width(font: &Font, text: &str) -> i32 {
    let mut w = 0;
    for ch in text.bytes() {
        match font.glyph(ch) {
            Some(g) => w += g.adv as i32,
            None => w += font.ascent as i32 / 3,
        }
    }
    w
}

/// Center a line box of `font` vertically around `cy`.
pub fn center_text_y(font: &Font, cy: i32) -> i32 {
    cy - font.line_height as i32 / 2
}
