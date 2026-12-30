use alloc::vec;
use alloc::vec::Vec;
use font8x8::{BASIC_FONTS, UnicodeFonts};
use toyboot_common::{Color, FramebufferInfo, PixelFormat, SelectionStyle};
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat as GopPixelFormat};

pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub stride: usize,
    pub pixel_format: PixelFormat,
    pub fb_addr: u64,
    pub fb_len: usize,
    backbuffer: Vec<u32>,
}

impl Canvas {
    pub fn from_gop(gop: &mut GraphicsOutput) -> Self {
        let mode = gop.current_mode_info();
        let (width, height) = mode.resolution();
        let stride = mode.stride();
        let pixel_format = match mode.pixel_format() {
            GopPixelFormat::Rgb => PixelFormat::Rgb,
            GopPixelFormat::Bgr => PixelFormat::Bgr,
            _ => PixelFormat::Unknown,
        };
        let mut fb = gop.frame_buffer();
        let fb_addr = fb.as_mut_ptr() as u64;
        let fb_len = fb.size();

        Self {
            width,
            height,
            stride,
            pixel_format,
            fb_addr,
            fb_len,
            backbuffer: vec![0u32; stride * height],
        }
    }

    pub fn framebuffer_info(&self) -> FramebufferInfo {
        FramebufferInfo {
            addr: self.fb_addr,
            len: self.fb_len,
            width: self.width,
            height: self.height,
            stride: self.stride,
            pixel_format: self.pixel_format,
        }
    }

    #[inline]
    fn pack(&self, c: Color) -> u32 {
        match self.pixel_format {
            PixelFormat::Rgb => (c.r as u32) | ((c.g as u32) << 8) | ((c.b as u32) << 16),
            _ => (c.b as u32) | ((c.g as u32) << 8) | ((c.r as u32) << 16),
        }
    }

    pub fn clear(&mut self, color: Color) {
        let px = self.pack(color);
        self.backbuffer.fill(px);
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: Color) {
        let px = self.pack(color);
        let x_end = (x + w).min(self.width);
        let y_end = (y + h).min(self.height);
        for row in y..y_end {
            let start = row * self.stride + x;
            let end = row * self.stride + x_end;
            self.backbuffer[start..end].fill(px);
        }
    }

    pub fn draw_rect(
        &mut self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        thickness: usize,
        color: Color,
    ) {
        if w == 0 || h == 0 {
            return;
        }
        self.fill_rect(x, y, w, thickness, color);
        self.fill_rect(x, y + h.saturating_sub(thickness), w, thickness, color);
        self.fill_rect(x, y, thickness, h, color);
        self.fill_rect(x + w.saturating_sub(thickness), y, thickness, h, color);
    }

    pub fn fill_rounded_rect(
        &mut self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        r: usize,
        color: Color,
    ) {
        if w == 0 || h == 0 {
            return;
        }
        let radius = r.min(w / 2).min(h / 2);
        for dy in 0..h {
            let inset = if dy < radius {
                let d = radius - dy;
                radius.saturating_sub(isqrt(radius * radius - d * d))
            } else if dy >= h - radius {
                let d = dy - (h - radius) + 1;
                radius.saturating_sub(isqrt(radius * radius - d * d))
            } else {
                0
            };
            self.fill_rect(x + inset, y + dy, w.saturating_sub(inset * 2), 1, color);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_selection(
        &mut self,
        style: SelectionStyle,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        accent: Color,
        panel_bg: Color,
    ) {
        match style {
            SelectionStyle::SolidBar => {
                self.fill_rect(x, y, w, h, accent);
            }
            SelectionStyle::Pill => {
                self.fill_rounded_rect(x, y, w, h, 8, accent);
            }
            SelectionStyle::Underline => {
                let tint = blend(panel_bg, accent, 42);
                self.fill_rect(x, y, w, h, tint);
                self.fill_rect(x, y + h.saturating_sub(3), w, 3, accent);
            }
            SelectionStyle::OutlineGlow => {
                let outer = blend(panel_bg, accent, 90);
                let fill = blend(panel_bg, accent, 32);
                self.fill_rect(x, y, w, h, fill);
                self.draw_rect(
                    x.saturating_sub(2),
                    y.saturating_sub(2),
                    w + 4,
                    h + 4,
                    2,
                    outer,
                );
                self.draw_rect(x, y, w, h, 2, accent);
            }
        }
    }

    pub fn draw_char(&mut self, x: usize, y: usize, ch: char, scale: usize, color: Color) {
        let glyph = BASIC_FONTS.get(ch).unwrap_or([0; 8]);
        let px = self.pack(color);
        for (row_idx, byte) in glyph.iter().enumerate() {
            for col_idx in 0..8 {
                if (byte >> col_idx) & 1 != 0 {
                    let gx = x + col_idx * scale;
                    let gy = y + row_idx * scale;
                    for sy in 0..scale {
                        let py = gy + sy;
                        if py >= self.height {
                            continue;
                        }
                        for sx in 0..scale {
                            let px_x = gx + sx;
                            if px_x < self.width {
                                self.backbuffer[py * self.stride + px_x] = px;
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn draw_text(&mut self, x: usize, y: usize, text: &str, scale: usize, color: Color) {
        let advance = 8 * scale;
        let mut cx = x;
        for ch in text.chars() {
            if cx + advance > self.width {
                break;
            }
            self.draw_char(cx, y, ch, scale, color);
            cx += advance;
        }
    }

    pub fn draw_text_centered(
        &mut self,
        center_x: usize,
        y: usize,
        text: &str,
        scale: usize,
        color: Color,
    ) {
        let text_w = text.chars().count() * 8 * scale;
        let x = center_x.saturating_sub(text_w / 2);
        self.draw_text(x, y, text, scale, color);
    }

    pub fn present(&self) {
        let dst = self.fb_addr as *mut u32;
        let count = self.backbuffer.len().min(self.fb_len / 4);
        unsafe {
            core::ptr::copy_nonoverlapping(self.backbuffer.as_ptr(), dst, count);
        }
    }
}

pub fn blend(a: Color, b: Color, alpha: u8) -> Color {
    let inv = 255u16 - alpha as u16;
    let al = alpha as u16;
    Color::rgb(
        ((a.r as u16 * inv + b.r as u16 * al) / 255) as u8,
        ((a.g as u16 * inv + b.g as u16 * al) / 255) as u8,
        ((a.b as u16 * inv + b.b as u16 * al) / 255) as u8,
    )
}

fn isqrt(n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let mut x = n;
    let mut y = x.div_ceil(2);
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}
