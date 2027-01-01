use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use font8x8::{BASIC_FONTS, UnicodeFonts};
use larpboot_common::{Color, FramebufferInfo, PixelFormat, SelectionStyle};
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat as GopPixelFormat};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryIcon {
    LarpBoot,
    Linux,
    Windows,
    Memory,
    Firmware,
    Customize,
}

pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub stride: usize,
    pub pixel_format: PixelFormat,
    pub fb_addr: u64,
    pub fb_len: usize,
    backbuffer: Vec<u32>,
    wallpaper_cache: Option<Vec<u32>>,
    has_bmp_wallpaper: bool,
    ascii_art: Option<String>,
    dirty_y0: usize,
    dirty_y1: usize,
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
            wallpaper_cache: None,
            has_bmp_wallpaper: false,
            ascii_art: None,
            dirty_y0: 0,
            dirty_y1: height,
        }
    }

    #[inline]
    fn mark_dirty_rows(&mut self, y0: usize, y1: usize) {
        if y0 < y1 {
            self.dirty_y0 = self.dirty_y0.min(y0);
            self.dirty_y1 = self.dirty_y1.max(y1.min(self.height));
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

    /// Decodes a 24-bit or 32-bit uncompressed BMP once and caches it pre-scaled
    /// to the GOP resolution so every redraw is an instant memory copy.
    pub fn load_wallpaper_bmp(&mut self, bytes: &[u8], dim_percent: u8) -> bool {
        if bytes.len() < 54 || &bytes[0..2] != b"BM" {
            return false;
        }
        let data_offset = u32::from_le_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]) as usize;
        let bmp_w_i = i32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]);
        let bmp_h_i = i32::from_le_bytes([bytes[22], bytes[23], bytes[24], bytes[25]]);
        let bpp = u16::from_le_bytes([bytes[28], bytes[29]]);
        let compression = u32::from_le_bytes([bytes[30], bytes[31], bytes[32], bytes[33]]);

        if bmp_w_i <= 0 || bmp_h_i == 0 || (bpp != 24 && bpp != 32) || compression != 0 {
            return false;
        }

        let bmp_w = bmp_w_i as usize;
        let top_down = bmp_h_i < 0;
        let bmp_h = bmp_h_i.unsigned_abs() as usize;
        let bytes_per_px = (bpp / 8) as usize;
        let row_stride = (bmp_w * bytes_per_px).div_ceil(4) * 4;

        if data_offset + row_stride * bmp_h > bytes.len() {
            return false;
        }

        let keep = 100u16.saturating_sub(dim_percent.min(90) as u16);
        let mut cache = vec![0u32; self.stride * self.height];
        let x_step = (bmp_w << 16) / self.width.max(1);
        let y_step = (bmp_h << 16) / self.height.max(1);

        let mut src_y_fp = 0usize;
        for y in 0..self.height {
            let src_y = src_y_fp >> 16;
            src_y_fp += y_step;
            let bmp_row = if top_down { src_y } else { bmp_h - 1 - src_y };
            let row_base = data_offset + bmp_row * row_stride;
            let dst_row = y * self.stride;

            let mut src_x_fp = 0usize;
            for x in 0..self.width {
                let px_off = row_base + (src_x_fp >> 16) * bytes_per_px;
                src_x_fp += x_step;
                let b = ((bytes[px_off] as u16 * keep) / 100) as u8;
                let g = ((bytes[px_off + 1] as u16 * keep) / 100) as u8;
                let r = ((bytes[px_off + 2] as u16 * keep) / 100) as u8;
                cache[dst_row + x] = self.pack(Color::rgb(r, g, b));
            }
        }

        self.wallpaper_cache = Some(cache);
        self.has_bmp_wallpaper = true;
        true
    }

    pub fn set_ascii_art(
        &mut self,
        art: Option<String>,
        bg: Color,
        accent: Color,
        muted: Color,
        opacity: u8,
    ) {
        self.ascii_art = art;
        self.refresh_ascii_background(bg, accent, muted, opacity);
    }

    /// Pre-renders the ASCII art into the cached background buffer so menu redraws
    /// remain a single zero-lag slice copy. Skips if a BMP wallpaper is active.
    pub fn refresh_ascii_background(
        &mut self,
        bg: Color,
        accent: Color,
        muted: Color,
        opacity: u8,
    ) {
        if self.has_bmp_wallpaper {
            return;
        }
        let Some(ref art) = self.ascii_art else {
            self.wallpaper_cache = None;
            return;
        };
        if opacity == 0 || art.trim().is_empty() {
            self.wallpaper_cache = None;
            return;
        }

        let mut rows: usize = 0;
        let mut cols: usize = 0;
        for line in art.lines() {
            rows += 1;
            cols = cols.max(line.len());
        }
        if rows == 0 || cols == 0 {
            self.wallpaper_cache = None;
            return;
        }

        let scale = if cols * 16 <= self.width && rows * 16 <= self.height {
            2
        } else {
            1
        };
        let glyph_w = 8 * scale;
        let glyph_h = 8 * scale;
        let ox = self.width.saturating_sub(cols * glyph_w) / 2;
        let oy = self.height.saturating_sub(rows * glyph_h) / 2;
        let alpha = ((opacity.min(100) as u16 * 255) / 100) as u8;

        let mut cache = vec![self.pack(bg); self.stride * self.height];
        let denom = rows.saturating_sub(1).max(1);

        for (row_idx, line) in art.lines().enumerate() {
            let y = oy + row_idx * glyph_h;
            if y + glyph_h > self.height {
                break;
            }
            let grad_t = ((row_idx * 255) / denom) as u8;
            let tint = blend(accent, muted, grad_t);
            let px = self.pack(blend(bg, tint, alpha));

            for (col_idx, byte) in line.bytes().enumerate() {
                if !byte.is_ascii_graphic() {
                    continue;
                }
                let x = ox + col_idx * glyph_w;
                if x + glyph_w > self.width {
                    break;
                }
                let glyph = BASIC_FONTS.get(byte as char).unwrap_or([0; 8]);
                for (gr, &bits) in glyph.iter().enumerate() {
                    if bits == 0 {
                        continue;
                    }
                    let gy = y + gr * scale;
                    for gc in 0..8 {
                        if (bits >> gc) & 1 != 0 {
                            let gx = x + gc * scale;
                            for sy in 0..scale {
                                let base = (gy + sy) * self.stride + gx;
                                cache[base..base + scale].fill(px);
                            }
                        }
                    }
                }
            }
        }

        self.wallpaper_cache = Some(cache);
    }

    pub fn has_wallpaper(&self) -> bool {
        self.wallpaper_cache.is_some()
    }

    pub fn has_bmp_wallpaper(&self) -> bool {
        self.has_bmp_wallpaper
    }

    pub fn has_ascii_bg(&self) -> bool {
        !self.has_bmp_wallpaper && self.wallpaper_cache.is_some()
    }

    pub fn clear_background(&mut self, fallback: Color) {
        if let Some(ref cache) = self.wallpaper_cache {
            self.backbuffer.copy_from_slice(cache);
            self.mark_dirty_rows(0, self.height);
        } else {
            self.clear(fallback);
        }
    }

    pub fn restore_background_rows(&mut self, y: usize, h: usize, fallback: Color) {
        let y_end = (y + h).min(self.height);
        if y >= y_end {
            return;
        }
        let start = y * self.stride;
        let end = y_end * self.stride;
        if let Some(ref cache) = self.wallpaper_cache {
            self.backbuffer[start..end].copy_from_slice(&cache[start..end]);
        } else {
            let px = self.pack(fallback);
            self.backbuffer[start..end].fill(px);
        }
        self.mark_dirty_rows(y, y_end);
    }

    pub fn clear(&mut self, color: Color) {
        let px = self.pack(color);
        self.backbuffer.fill(px);
        self.mark_dirty_rows(0, self.height);
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: Color) {
        let px = self.pack(color);
        let x_end = (x + w).min(self.width);
        let y_end = (y + h).min(self.height);
        if x >= x_end || y >= y_end {
            return;
        }
        for row in y..y_end {
            let start = row * self.stride + x;
            let end = row * self.stride + x_end;
            self.backbuffer[start..end].fill(px);
        }
        self.mark_dirty_rows(y, y_end);
    }

    /// Blends `color` over the cached background (or current backbuffer) so the
    /// boot menu panel stays readable while letting ASCII/BMP artwork ghost through.
    pub fn fill_rect_translucent(
        &mut self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        color: Color,
        alpha: u8,
    ) {
        let x_end = (x + w).min(self.width);
        let y_end = (y + h).min(self.height);
        if x >= x_end || y >= y_end {
            return;
        }
        let inv = 255u16 - alpha as u16;
        let al = alpha as u16;
        let is_rgb = matches!(self.pixel_format, PixelFormat::Rgb);
        for row in y..y_end {
            let row_off = row * self.stride;
            for col in x..x_end {
                let idx = row_off + col;
                let bg_px = self
                    .wallpaper_cache
                    .as_ref()
                    .map_or(self.backbuffer[idx], |c| c[idx]);
                let (br, bg_g, bb) = if is_rgb {
                    (
                        (bg_px & 0xFF) as u16,
                        ((bg_px >> 8) & 0xFF) as u16,
                        ((bg_px >> 16) & 0xFF) as u16,
                    )
                } else {
                    (
                        ((bg_px >> 16) & 0xFF) as u16,
                        ((bg_px >> 8) & 0xFF) as u16,
                        (bg_px & 0xFF) as u16,
                    )
                };
                let out = Color::rgb(
                    ((br * inv + color.r as u16 * al) / 255) as u8,
                    ((bg_g * inv + color.g as u16 * al) / 255) as u8,
                    ((bb * inv + color.b as u16 * al) / 255) as u8,
                );
                self.backbuffer[idx] = self.pack(out);
            }
        }
        self.mark_dirty_rows(y, y_end);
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
        let glyph_span = 8 * scale;
        if x + glyph_span > self.width || y + glyph_span > self.height {
            return;
        }
        let glyph = BASIC_FONTS.get(ch).unwrap_or([0; 8]);
        let px = self.pack(color);
        for (row_idx, &byte) in glyph.iter().enumerate() {
            if byte == 0 {
                continue;
            }
            let gy = y + row_idx * scale;
            for col_idx in 0..8 {
                if (byte >> col_idx) & 1 != 0 {
                    let gx = x + col_idx * scale;
                    for sy in 0..scale {
                        let base = (gy + sy) * self.stride + gx;
                        self.backbuffer[base..base + scale].fill(px);
                    }
                }
            }
        }
        self.mark_dirty_rows(y, y + glyph_span);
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

    /// Draws a crisp 16x16 monochrome vector-like icon for a boot menu row.
    pub fn draw_entry_icon(&mut self, x: usize, y: usize, icon: EntryIcon, color: Color) {
        match icon {
            EntryIcon::Windows => {
                // Classic 4-pane window grid
                self.fill_rect(x + 1, y + 1, 6, 6, color);
                self.fill_rect(x + 9, y + 1, 6, 6, color);
                self.fill_rect(x + 1, y + 9, 6, 6, color);
                self.fill_rect(x + 9, y + 9, 6, 6, color);
            }
            EntryIcon::Linux => {
                // Terminal frame with >_ prompt
                self.draw_rect(x, y + 1, 16, 14, 2, color);
                self.fill_rect(x + 4, y + 5, 2, 2, color);
                self.fill_rect(x + 6, y + 7, 2, 2, color);
                self.fill_rect(x + 4, y + 9, 2, 2, color);
                self.fill_rect(x + 9, y + 10, 4, 2, color);
            }
            EntryIcon::LarpBoot => {
                // Geometric stepped diamond crest
                self.fill_rect(x + 6, y + 1, 4, 2, color);
                self.fill_rect(x + 4, y + 3, 8, 2, color);
                self.fill_rect(x + 2, y + 5, 12, 2, color);
                self.fill_rect(x + 1, y + 7, 14, 2, color);
                self.fill_rect(x + 2, y + 9, 12, 2, color);
                self.fill_rect(x + 4, y + 11, 8, 2, color);
                self.fill_rect(x + 6, y + 13, 4, 2, color);
            }
            EntryIcon::Memory => {
                // RAM IC chip with side pins
                self.draw_rect(x + 3, y + 2, 10, 12, 2, color);
                self.fill_rect(x + 6, y + 6, 4, 4, color);
                for dy in [4, 7, 10] {
                    self.fill_rect(x, y + dy, 3, 2, color);
                    self.fill_rect(x + 13, y + dy, 3, 2, color);
                }
            }
            EntryIcon::Firmware => {
                // UEFI chip / crosshair
                self.draw_rect(x + 2, y + 2, 12, 12, 2, color);
                self.fill_rect(x + 7, y, 2, 3, color);
                self.fill_rect(x + 7, y + 13, 2, 3, color);
                self.fill_rect(x, y + 7, 3, 2, color);
                self.fill_rect(x + 13, y + 7, 3, 2, color);
                self.fill_rect(x + 6, y + 6, 4, 4, color);
            }
            EntryIcon::Customize => {
                // Three horizontal slider tracks with knobs
                self.fill_rect(x + 1, y + 3, 14, 2, color);
                self.fill_rect(x + 4, y + 1, 3, 6, color);
                self.fill_rect(x + 1, y + 8, 14, 2, color);
                self.fill_rect(x + 10, y + 6, 3, 6, color);
                self.fill_rect(x + 1, y + 13, 14, 2, color);
                self.fill_rect(x + 6, y + 11, 3, 6, color);
            }
        }
    }

    pub fn present(&mut self) {
        if self.dirty_y0 >= self.dirty_y1 {
            return;
        }
        let max_pixels = self.fb_len / 4;
        let start = (self.dirty_y0 * self.stride).min(max_pixels);
        let end = (self.dirty_y1 * self.stride).min(max_pixels);
        let count = end.saturating_sub(start);
        if count > 0 {
            let dst = self.fb_addr as *mut u32;
            unsafe {
                core::ptr::copy_nonoverlapping(
                    self.backbuffer.as_ptr().add(start),
                    dst.add(start),
                    count,
                );
            }
        }
        self.dirty_y0 = self.height;
        self.dirty_y1 = 0;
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
