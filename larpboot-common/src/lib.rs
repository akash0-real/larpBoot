#![no_std]

pub mod boot_info;
pub mod config;

pub use boot_info::{
    BootInfo, FramebufferInfo, LARPBOOT_MAGIC, MemoryKind, MemoryRegion, PixelFormat,
};
pub use config::{
    ASCII_BG_ESP_PATH, CONFIG_ESP_PATH, Color, CustomEntry, DEFAULT_EASTER_EGGS, EasterEggMode,
    LarpBootConfig, MAX_CONFIG_SERIALIZE_LEN, MAX_CUSTOM_ENTRIES, NavBehavior, SelectionStyle,
    ThemePreset, WALLPAPER_ESP_PATH,
};
