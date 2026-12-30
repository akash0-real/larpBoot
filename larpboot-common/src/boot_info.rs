use crate::config::Color;

/// Magic value identifying a valid LarpBoot handoff structure ("LARPOS01").
pub const LARPBOOT_MAGIC: u64 = 0x4C41_5250_4F53_3031;

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    Rgb = 0,
    Bgr = 1,
    Unknown = 2,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FramebufferInfo {
    pub addr: u64,
    pub len: usize,
    pub width: usize,
    pub height: usize,
    pub stride: usize,
    pub pixel_format: PixelFormat,
}

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryKind {
    Usable = 0,
    Reserved = 1,
    AcpiReclaimable = 2,
    BootloaderReclaimable = 3,
    KernelAndModules = 4,
    Framebuffer = 5,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MemoryRegion {
    pub start: u64,
    pub len: u64,
    pub kind: MemoryKind,
}

/// Structure passed from `larpboot` to `kernel` (`_start(boot_info: &'static BootInfo) -> !`).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BootInfo {
    pub magic: u64,
    pub framebuffer: FramebufferInfo,
    pub memory_regions_ptr: u64,
    pub memory_region_count: usize,
    pub total_usable_bytes: u64,
    pub theme_bg: Color,
    pub theme_fg: Color,
    pub theme_accent: Color,
    pub boot_message: [u8; 96],
    pub boot_message_len: usize,
}

impl BootInfo {
    pub fn boot_message_str(&self) -> &str {
        let len = self.boot_message_len.min(self.boot_message.len());
        core::str::from_utf8(&self.boot_message[..len]).unwrap_or("")
    }

    pub fn set_boot_message(&mut self, msg: &str) {
        let bytes = msg.as_bytes();
        let len = bytes.len().min(self.boot_message.len());
        self.boot_message[..len].copy_from_slice(&bytes[..len]);
        self.boot_message_len = len;
    }
}
