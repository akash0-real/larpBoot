#![no_std]

pub mod boot_info;
pub mod config;

pub use boot_info::{
    BootInfo, FramebufferInfo, MemoryKind, MemoryRegion, PixelFormat, TOYBOOT_MAGIC,
};
pub use config::{
    Color, DEFAULT_EASTER_EGGS, EasterEggMode, NavBehavior, SelectionStyle, ThemePreset,
    ToyBootConfig,
};
