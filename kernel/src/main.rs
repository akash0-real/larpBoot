#![no_std]
#![no_main]

use core::arch::asm;
use core::fmt::{self, Write};
use core::panic::PanicInfo;
use font8x8::{BASIC_FONTS, UnicodeFonts};
use larpboot_common::{BootInfo, Color, FramebufferInfo, LARPBOOT_MAGIC, PixelFormat};

#[unsafe(no_mangle)]
pub extern "sysv64" fn _start(boot_info: &'static BootInfo) -> ! {
    serial_init();

    if boot_info.magic != LARPBOOT_MAGIC {
        serial_println("[larpOS] ERROR: invalid BootInfo magic");
        hlt_loop();
    }

    let usable_mb = boot_info.total_usable_bytes / (1024 * 1024);
    serial_println("[larpOS] Kernel booted via LarpBoot!");
    let _ = writeln!(
        SerialPort,
        "[larpOS] Framebuffer: {}x{} | Usable RAM: {} MiB | Regions: {}",
        boot_info.framebuffer.width,
        boot_info.framebuffer.height,
        usable_mb,
        boot_info.memory_region_count
    );
    let egg = boot_info.boot_message_str();
    if !egg.is_empty() {
        let _ = writeln!(SerialPort, "[larpOS] Boot tagline: {}", egg);
    }

    draw_welcome_screen(boot_info, usable_mb, egg);
    hlt_loop()
}

fn draw_welcome_screen(boot_info: &BootInfo, usable_mb: u64, egg: &str) {
    let fb = &boot_info.framebuffer;
    if fb.addr == 0 || fb.len == 0 {
        return;
    }

    clear_fb(fb, boot_info.theme_bg);
    fill_rect(
        fb,
        48,
        48,
        fb.width.saturating_sub(96),
        4,
        boot_info.theme_accent,
    );
    draw_text(
        fb,
        56,
        76,
        "larpOS Kernel Online",
        3,
        boot_info.theme_accent,
    );
    draw_text(
        fb,
        56,
        124,
        "Handed off cleanly from LarpBoot UEFI bootloader.",
        2,
        boot_info.theme_fg,
    );

    if !egg.is_empty() {
        draw_text(fb, 56, 170, egg, 2, boot_info.theme_accent);
    }

    let mut line_buf = StackBuf::new();
    let _ = write!(
        line_buf,
        "Display: {}x{}   Usable RAM: {} MiB   Map Regions: {}",
        fb.width, fb.height, usable_mb, boot_info.memory_region_count
    );
    draw_text(fb, 56, 224, line_buf.as_str(), 2, boot_info.theme_fg);
    draw_text(
        fb,
        56,
        270,
        "CPU halted cleanly in kernel idle loop.",
        2,
        Color::rgb(139, 148, 158),
    );
}

#[inline]
fn pack_color(fmt: PixelFormat, c: Color) -> u32 {
    match fmt {
        PixelFormat::Rgb => (c.r as u32) | ((c.g as u32) << 8) | ((c.b as u32) << 16),
        _ => (c.b as u32) | ((c.g as u32) << 8) | ((c.r as u32) << 16),
    }
}

fn clear_fb(fb: &FramebufferInfo, color: Color) {
    let px = pack_color(fb.pixel_format, color);
    let count = (fb.stride * fb.height).min(fb.len / 4);
    let px64 = (px as u64) | ((px as u64) << 32);
    let ptr64 = fb.addr as *mut u64;
    let pairs = count / 2;
    for i in 0..pairs {
        unsafe {
            ptr64.add(i).write_volatile(px64);
        }
    }
    if count & 1 != 0 {
        unsafe {
            (fb.addr as *mut u32).add(count - 1).write_volatile(px);
        }
    }
}

fn fill_rect(fb: &FramebufferInfo, x: usize, y: usize, w: usize, h: usize, color: Color) {
    let px = pack_color(fb.pixel_format, color);
    let ptr = fb.addr as *mut u32;
    let max_pixels = fb.len / 4;
    let x_end = (x + w).min(fb.width);
    let y_end = (y + h).min(fb.height);
    for row in y..y_end {
        for col in x..x_end {
            let idx = row * fb.stride + col;
            if idx < max_pixels {
                unsafe {
                    ptr.add(idx).write_volatile(px);
                }
            }
        }
    }
}

fn draw_text(fb: &FramebufferInfo, x: usize, y: usize, text: &str, scale: usize, color: Color) {
    let glyph_span = 8 * scale;
    if y + glyph_span > fb.height {
        return;
    }
    let px = pack_color(fb.pixel_format, color);
    let ptr = fb.addr as *mut u32;
    let max_pixels = fb.len / 4;
    let mut cx = x;

    for ch in text.chars() {
        if cx + glyph_span > fb.width {
            break;
        }
        let glyph = BASIC_FONTS.get(ch).unwrap_or([0; 8]);
        for (row_idx, &byte) in glyph.iter().enumerate() {
            if byte == 0 {
                continue;
            }
            for col_idx in 0..8 {
                if (byte >> col_idx) & 1 != 0 {
                    for sy in 0..scale {
                        let row_base =
                            (y + row_idx * scale + sy) * fb.stride + cx + col_idx * scale;
                        if row_base + scale <= max_pixels {
                            for sx in 0..scale {
                                unsafe {
                                    ptr.add(row_base + sx).write_volatile(px);
                                }
                            }
                        }
                    }
                }
            }
        }
        cx += glyph_span;
    }
}

struct StackBuf {
    data: [u8; 160],
    len: usize,
}

impl StackBuf {
    fn new() -> Self {
        Self {
            data: [0; 160],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.data[..self.len]).unwrap_or("")
    }
}

impl Write for StackBuf {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let b = s.as_bytes();
        let n = b.len().min(self.data.len() - self.len);
        self.data[self.len..self.len + n].copy_from_slice(&b[..n]);
        self.len += n;
        Ok(())
    }
}

struct SerialPort;

fn outb(port: u16, val: u8) {
    unsafe {
        asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack, preserves_flags));
    }
}

fn inb(port: u16) -> u8 {
    let val: u8;
    unsafe {
        asm!("in al, dx", out("al") val, in("dx") port, options(nomem, nostack, preserves_flags));
    }
    val
}

fn serial_init() {
    const COM1: u16 = 0x3F8;
    outb(COM1 + 1, 0x00);
    outb(COM1 + 3, 0x80);
    outb(COM1, 0x03);
    outb(COM1 + 1, 0x00);
    outb(COM1 + 3, 0x03);
    outb(COM1 + 2, 0xC7);
    outb(COM1 + 4, 0x0B);
}

fn serial_write_byte(b: u8) {
    const COM1: u16 = 0x3F8;
    while (inb(COM1 + 5) & 0x20) == 0 {}
    outb(COM1, b);
}

fn serial_println(s: &str) {
    for b in s.bytes() {
        serial_write_byte(b);
    }
    serial_write_byte(b'\r');
    serial_write_byte(b'\n');
}

impl Write for SerialPort {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            if b == b'\n' {
                serial_write_byte(b'\r');
            }
            serial_write_byte(b);
        }
        Ok(())
    }
}

fn hlt_loop() -> ! {
    loop {
        unsafe {
            asm!("hlt", options(nomem, nostack, preserves_flags));
        }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    serial_println("[larpOS] KERNEL PANIC");
    hlt_loop()
}
