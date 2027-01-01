use core::fmt::{self, Write};

pub const CONFIG_ESP_PATH: &str = "\\EFI\\LarpBoot\\config.toml";
pub const WALLPAPER_ESP_PATH: &str = "\\EFI\\LarpBoot\\wallpaper.bmp";
pub const ASCII_BG_ESP_PATH: &str = "\\EFI\\LarpBoot\\ascii.txt";
pub const MAX_CUSTOM_MSG_LEN: usize = 72;
pub const MAX_WALLPAPER_NAME_LEN: usize = 64;
pub const MAX_ASCII_NAME_LEN: usize = 64;
pub const MAX_ENTRY_TITLE_LEN: usize = 48;
pub const MAX_ENTRY_PATH_LEN: usize = 96;
pub const MAX_CUSTOM_ENTRIES: usize = 6;
pub const MAX_CONFIG_SERIALIZE_LEN: usize = 4096;

pub const DEFAULT_EASTER_EGGS: &[&str] = &[
    "Loading the greatness...",
    "Waking up the silicon...",
    "Bribing the memory controller...",
    "Politely asking the CPU to cooperate...",
    "Counting every byte twice...",
    "Warming up the framebuffer...",
    "Booting larpOS at plaid speed...",
    "No bloatware found. Proceeding.",
];

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn parse_hex(s: &str) -> Option<Self> {
        let hex = s.trim().trim_matches('"').trim_start_matches('#');
        if hex.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(Self { r, g, b })
    }

    pub fn write_hex(&self, out: &mut impl Write) -> fmt::Result {
        write!(out, "#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionStyle {
    SolidBar,
    Pill,
    Underline,
    OutlineGlow,
}

impl SelectionStyle {
    pub const ALL: [Self; 4] = [
        Self::SolidBar,
        Self::Pill,
        Self::Underline,
        Self::OutlineGlow,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SolidBar => "solid-bar",
            Self::Pill => "pill",
            Self::Underline => "underline",
            Self::OutlineGlow => "outline-glow",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::SolidBar => "Solid Bar (GRUB)",
            Self::Pill => "Rounded Pill",
            Self::Underline => "Accent Underline",
            Self::OutlineGlow => "Outline Glow",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().trim_matches('"') {
            "solid-bar" | "bar" => Some(Self::SolidBar),
            "pill" => Some(Self::Pill),
            "underline" => Some(Self::Underline),
            "outline-glow" | "glow" => Some(Self::OutlineGlow),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::SolidBar => Self::Pill,
            Self::Pill => Self::Underline,
            Self::Underline => Self::OutlineGlow,
            Self::OutlineGlow => Self::SolidBar,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::SolidBar => Self::OutlineGlow,
            Self::Pill => Self::SolidBar,
            Self::Underline => Self::Pill,
            Self::OutlineGlow => Self::Underline,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavBehavior {
    Wrap,
    Clamp,
}

impl NavBehavior {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Wrap => "wrap",
            Self::Clamp => "clamp",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Wrap => "Wrap Around",
            Self::Clamp => "Stop at Edges",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().trim_matches('"') {
            "wrap" => Some(Self::Wrap),
            "clamp" | "stop" => Some(Self::Clamp),
            _ => None,
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Self::Wrap => Self::Clamp,
            Self::Clamp => Self::Wrap,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EasterEggMode {
    Random,
    Sequential,
    Off,
}

impl EasterEggMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Random => "random",
            Self::Sequential => "sequential",
            Self::Off => "off",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Random => "Random",
            Self::Sequential => "Sequential",
            Self::Off => "Off",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().trim_matches('"') {
            "random" => Some(Self::Random),
            "sequential" | "seq" => Some(Self::Sequential),
            "off" | "none" => Some(Self::Off),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Random => Self::Sequential,
            Self::Sequential => Self::Off,
            Self::Off => Self::Random,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Random => Self::Off,
            Self::Sequential => Self::Random,
            Self::Off => Self::Sequential,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemePreset {
    ClassicGrub,
    LarpNight,
    CyberNeon,
    SolarAmber,
    MonoPaper,
}

impl ThemePreset {
    pub const ALL: [Self; 5] = [
        Self::LarpNight,
        Self::ClassicGrub,
        Self::CyberNeon,
        Self::SolarAmber,
        Self::MonoPaper,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ClassicGrub => "classic-grub",
            Self::LarpNight => "larp-night",
            Self::CyberNeon => "cyber-neon",
            Self::SolarAmber => "solar-amber",
            Self::MonoPaper => "mono-paper",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::ClassicGrub => "Classic GRUB",
            Self::LarpNight => "Larp Night",
            Self::CyberNeon => "Cyber Neon",
            Self::SolarAmber => "Solar Amber",
            Self::MonoPaper => "Mono Paper",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().trim_matches('"') {
            "classic-grub" => Some(Self::ClassicGrub),
            "larp-night" | "toy-night" => Some(Self::LarpNight),
            "cyber-neon" => Some(Self::CyberNeon),
            "solar-amber" => Some(Self::SolarAmber),
            "mono-paper" => Some(Self::MonoPaper),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::LarpNight => Self::ClassicGrub,
            Self::ClassicGrub => Self::CyberNeon,
            Self::CyberNeon => Self::SolarAmber,
            Self::SolarAmber => Self::MonoPaper,
            Self::MonoPaper => Self::LarpNight,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::LarpNight => Self::MonoPaper,
            Self::ClassicGrub => Self::LarpNight,
            Self::CyberNeon => Self::ClassicGrub,
            Self::SolarAmber => Self::CyberNeon,
            Self::MonoPaper => Self::SolarAmber,
        }
    }
}

/// User-defined `[[entry]]` boot entry in `config.toml`.
/// Fixed-size and `no_std` safe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustomEntry {
    pub title: [u8; MAX_ENTRY_TITLE_LEN],
    pub title_len: usize,
    pub path: [u8; MAX_ENTRY_PATH_LEN],
    pub path_len: usize,
}

impl Default for CustomEntry {
    fn default() -> Self {
        Self::empty()
    }
}

impl CustomEntry {
    pub const fn empty() -> Self {
        Self {
            title: [0; MAX_ENTRY_TITLE_LEN],
            title_len: 0,
            path: [0; MAX_ENTRY_PATH_LEN],
            path_len: 0,
        }
    }

    pub fn new(title: &str, path: &str) -> Self {
        let mut entry = Self::empty();
        entry.set_title(title);
        entry.set_path(path);
        entry
    }

    pub fn title_str(&self) -> &str {
        let len = self.title_len.min(MAX_ENTRY_TITLE_LEN);
        core::str::from_utf8(&self.title[..len]).unwrap_or("")
    }

    pub fn path_str(&self) -> &str {
        let len = self.path_len.min(MAX_ENTRY_PATH_LEN);
        core::str::from_utf8(&self.path[..len]).unwrap_or("")
    }

    pub fn set_title(&mut self, s: &str) {
        let bytes = s.trim().as_bytes();
        let len = bytes.len().min(MAX_ENTRY_TITLE_LEN);
        self.title = [0; MAX_ENTRY_TITLE_LEN];
        self.title[..len].copy_from_slice(&bytes[..len]);
        self.title_len = len;
    }

    /// Stores an EFI path, normalizing forward slashes `/` to UEFI backslashes `\`.
    pub fn set_path(&mut self, s: &str) {
        let trimmed = s.trim();
        self.path = [0; MAX_ENTRY_PATH_LEN];
        let mut len = 0;
        for &b in trimmed.as_bytes() {
            if len >= MAX_ENTRY_PATH_LEN {
                break;
            }
            self.path[len] = if b == b'/' { b'\\' } else { b };
            len += 1;
        }
        self.path_len = len;
    }

    pub fn is_valid(&self) -> bool {
        self.title_len > 0 && self.path_len > 0
    }
}

/// Complete customizable bootloader configuration.
/// Fixed-size, `no_std`, and safe to parse from untrusted disk input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LarpBootConfig {
    pub preset: ThemePreset,
    pub bg: Color,
    pub panel_bg: Color,
    pub fg: Color,
    pub muted: Color,
    pub accent: Color,
    pub accent_fg: Color,
    pub border: Color,
    pub selection_style: SelectionStyle,
    pub nav_behavior: NavBehavior,
    pub timeout_secs: u8,
    pub animation_speed: u8,
    pub show_border: bool,
    pub show_kernel_logs: bool,
    pub easter_egg_mode: EasterEggMode,
    pub easter_egg_index: u8,
    pub custom_easter_egg: [u8; MAX_CUSTOM_MSG_LEN],
    pub custom_easter_egg_len: usize,
    pub wallpaper: [u8; MAX_WALLPAPER_NAME_LEN],
    pub wallpaper_len: usize,
    pub wallpaper_dim: u8,
    pub ascii_bg: [u8; MAX_ASCII_NAME_LEN],
    pub ascii_bg_len: usize,
    pub ascii_opacity: u8,
    pub default_entry: [u8; MAX_ENTRY_TITLE_LEN],
    pub default_entry_len: usize,
    pub custom_entries: [CustomEntry; MAX_CUSTOM_ENTRIES],
    pub custom_entries_len: usize,
}

impl Default for LarpBootConfig {
    fn default() -> Self {
        Self::from_preset(ThemePreset::LarpNight)
    }
}

impl LarpBootConfig {
    pub fn from_preset(preset: ThemePreset) -> Self {
        let mut cfg = Self {
            preset,
            bg: Color::rgb(13, 17, 23),
            panel_bg: Color::rgb(22, 27, 34),
            fg: Color::rgb(230, 237, 243),
            muted: Color::rgb(139, 148, 158),
            accent: Color::rgb(88, 166, 255),
            accent_fg: Color::rgb(13, 17, 23),
            border: Color::rgb(48, 54, 61),
            selection_style: SelectionStyle::Pill,
            nav_behavior: NavBehavior::Wrap,
            timeout_secs: 8,
            animation_speed: 3,
            show_border: true,
            show_kernel_logs: true,
            easter_egg_mode: EasterEggMode::Random,
            easter_egg_index: 0,
            custom_easter_egg: [0; MAX_CUSTOM_MSG_LEN],
            custom_easter_egg_len: 0,
            wallpaper: [0; MAX_WALLPAPER_NAME_LEN],
            wallpaper_len: 0,
            wallpaper_dim: 35,
            ascii_bg: [0; MAX_ASCII_NAME_LEN],
            ascii_bg_len: 0,
            ascii_opacity: 40,
            default_entry: [0; MAX_ENTRY_TITLE_LEN],
            default_entry_len: 0,
            custom_entries: [CustomEntry::empty(); MAX_CUSTOM_ENTRIES],
            custom_entries_len: 0,
        };
        cfg.set_ascii_bg("ascii.txt");
        cfg.apply_preset_colors(preset);
        cfg
    }

    pub fn apply_preset_colors(&mut self, preset: ThemePreset) {
        self.preset = preset;
        match preset {
            ThemePreset::ClassicGrub => {
                self.bg = Color::rgb(0, 0, 0);
                self.panel_bg = Color::rgb(12, 12, 12);
                self.fg = Color::rgb(212, 212, 212);
                self.muted = Color::rgb(136, 136, 136);
                self.accent = Color::rgb(212, 212, 212);
                self.accent_fg = Color::rgb(0, 0, 0);
                self.border = Color::rgb(170, 170, 170);
                self.selection_style = SelectionStyle::SolidBar;
            }
            ThemePreset::LarpNight => {
                self.bg = Color::rgb(13, 17, 23);
                self.panel_bg = Color::rgb(22, 27, 34);
                self.fg = Color::rgb(230, 237, 243);
                self.muted = Color::rgb(139, 148, 158);
                self.accent = Color::rgb(88, 166, 255);
                self.accent_fg = Color::rgb(13, 17, 23);
                self.border = Color::rgb(48, 54, 61);
                self.selection_style = SelectionStyle::Pill;
            }
            ThemePreset::CyberNeon => {
                self.bg = Color::rgb(10, 8, 22);
                self.panel_bg = Color::rgb(18, 14, 38);
                self.fg = Color::rgb(238, 244, 255);
                self.muted = Color::rgb(142, 136, 184);
                self.accent = Color::rgb(0, 240, 181);
                self.accent_fg = Color::rgb(10, 8, 22);
                self.border = Color::rgb(122, 66, 255);
                self.selection_style = SelectionStyle::OutlineGlow;
            }
            ThemePreset::SolarAmber => {
                self.bg = Color::rgb(24, 18, 12);
                self.panel_bg = Color::rgb(36, 27, 18);
                self.fg = Color::rgb(252, 236, 208);
                self.muted = Color::rgb(186, 154, 114);
                self.accent = Color::rgb(255, 168, 38);
                self.accent_fg = Color::rgb(24, 18, 12);
                self.border = Color::rgb(112, 78, 38);
                self.selection_style = SelectionStyle::Underline;
            }
            ThemePreset::MonoPaper => {
                self.bg = Color::rgb(244, 241, 234);
                self.panel_bg = Color::rgb(255, 253, 249);
                self.fg = Color::rgb(24, 24, 27);
                self.muted = Color::rgb(102, 102, 110);
                self.accent = Color::rgb(24, 24, 27);
                self.accent_fg = Color::rgb(244, 241, 234);
                self.border = Color::rgb(194, 188, 176);
                self.selection_style = SelectionStyle::SolidBar;
            }
        }
    }

    pub fn custom_easter_egg_str(&self) -> &str {
        let len = self.custom_easter_egg_len.min(MAX_CUSTOM_MSG_LEN);
        core::str::from_utf8(&self.custom_easter_egg[..len]).unwrap_or("")
    }

    pub fn set_custom_easter_egg(&mut self, msg: &str) {
        let trimmed = msg.trim();
        let bytes = trimmed.as_bytes();
        let len = bytes.len().min(MAX_CUSTOM_MSG_LEN);
        self.custom_easter_egg = [0; MAX_CUSTOM_MSG_LEN];
        self.custom_easter_egg[..len].copy_from_slice(&bytes[..len]);
        self.custom_easter_egg_len = len;
    }

    pub fn wallpaper_str(&self) -> &str {
        let len = self.wallpaper_len.min(MAX_WALLPAPER_NAME_LEN);
        core::str::from_utf8(&self.wallpaper[..len]).unwrap_or("")
    }

    pub fn set_wallpaper(&mut self, name: &str) {
        let trimmed = name.trim();
        let bytes = trimmed.as_bytes();
        let len = bytes.len().min(MAX_WALLPAPER_NAME_LEN);
        self.wallpaper = [0; MAX_WALLPAPER_NAME_LEN];
        self.wallpaper[..len].copy_from_slice(&bytes[..len]);
        self.wallpaper_len = len;
    }

    pub fn ascii_bg_str(&self) -> &str {
        let len = self.ascii_bg_len.min(MAX_ASCII_NAME_LEN);
        core::str::from_utf8(&self.ascii_bg[..len]).unwrap_or("")
    }

    pub fn set_ascii_bg(&mut self, name: &str) {
        let trimmed = name.trim();
        let bytes = trimmed.as_bytes();
        let len = bytes.len().min(MAX_ASCII_NAME_LEN);
        self.ascii_bg = [0; MAX_ASCII_NAME_LEN];
        self.ascii_bg[..len].copy_from_slice(&bytes[..len]);
        self.ascii_bg_len = len;
    }

    pub fn default_entry_str(&self) -> &str {
        let len = self.default_entry_len.min(MAX_ENTRY_TITLE_LEN);
        core::str::from_utf8(&self.default_entry[..len]).unwrap_or("")
    }

    pub fn set_default_entry(&mut self, name: &str) {
        let bytes = name.trim().as_bytes();
        let len = bytes.len().min(MAX_ENTRY_TITLE_LEN);
        self.default_entry = [0; MAX_ENTRY_TITLE_LEN];
        self.default_entry[..len].copy_from_slice(&bytes[..len]);
        self.default_entry_len = len;
    }

    pub fn custom_entries_slice(&self) -> &[CustomEntry] {
        let len = self.custom_entries_len.min(MAX_CUSTOM_ENTRIES);
        &self.custom_entries[..len]
    }

    pub fn push_custom_entry(&mut self, entry: CustomEntry) -> bool {
        if !entry.is_valid() || self.custom_entries_len >= MAX_CUSTOM_ENTRIES {
            return false;
        }
        self.custom_entries[self.custom_entries_len] = entry;
        self.custom_entries_len += 1;
        true
    }

    /// Picks the Easter egg message for this boot based on mode and a seed (e.g., TSC / timer).
    pub fn pick_easter_egg(&self, seed: u64) -> Option<&str> {
        match self.easter_egg_mode {
            EasterEggMode::Off => None,
            EasterEggMode::Random => {
                let custom = self.custom_easter_egg_str();
                if !custom.is_empty() && (seed & 1) == 0 {
                    return Some(custom);
                }
                let idx = (seed as usize) % DEFAULT_EASTER_EGGS.len();
                Some(DEFAULT_EASTER_EGGS[idx])
            }
            EasterEggMode::Sequential => {
                let custom = self.custom_easter_egg_str();
                if !custom.is_empty() {
                    return Some(custom);
                }
                let idx = (self.easter_egg_index as usize) % DEFAULT_EASTER_EGGS.len();
                Some(DEFAULT_EASTER_EGGS[idx])
            }
        }
    }

    /// Parses a TOML-like configuration file safely. Unknown keys or invalid values
    /// are silently skipped so a broken config can never prevent booting.
    pub fn parse(src: &str) -> Self {
        let mut cfg = Self::default();
        let mut in_entry = false;
        let mut pending = CustomEntry::empty();

        for raw_line in src.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') {
                if in_entry {
                    cfg.push_custom_entry(pending);
                    pending = CustomEntry::empty();
                }
                in_entry = line == "[[entry]]";
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            if in_entry {
                match key {
                    "title" => pending.set_title(val.trim_matches('"')),
                    "path" => pending.set_path(val.trim_matches('"')),
                    _ => {}
                }
                continue;
            }
            match key {
                "preset" => {
                    if let Some(p) = ThemePreset::parse(val) {
                        cfg.apply_preset_colors(p);
                    }
                }
                "bg" => {
                    if let Some(c) = Color::parse_hex(val) {
                        cfg.bg = c;
                    }
                }
                "panel_bg" => {
                    if let Some(c) = Color::parse_hex(val) {
                        cfg.panel_bg = c;
                    }
                }
                "fg" => {
                    if let Some(c) = Color::parse_hex(val) {
                        cfg.fg = c;
                    }
                }
                "muted" => {
                    if let Some(c) = Color::parse_hex(val) {
                        cfg.muted = c;
                    }
                }
                "accent" => {
                    if let Some(c) = Color::parse_hex(val) {
                        cfg.accent = c;
                    }
                }
                "accent_fg" => {
                    if let Some(c) = Color::parse_hex(val) {
                        cfg.accent_fg = c;
                    }
                }
                "border" => {
                    if let Some(c) = Color::parse_hex(val) {
                        cfg.border = c;
                    }
                }
                "selection_style" => {
                    if let Some(s) = SelectionStyle::parse(val) {
                        cfg.selection_style = s;
                    }
                }
                "nav_behavior" => {
                    if let Some(n) = NavBehavior::parse(val) {
                        cfg.nav_behavior = n;
                    }
                }
                "timeout_secs" => {
                    if let Ok(n) = val.parse::<u8>() {
                        cfg.timeout_secs = n.min(60);
                    }
                }
                "animation_speed" => {
                    if let Ok(n) = val.parse::<u8>() {
                        cfg.animation_speed = n.clamp(1, 5);
                    }
                }
                "show_border" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.show_border = b;
                    }
                }
                "show_kernel_logs" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.show_kernel_logs = b;
                    }
                }
                "easter_egg_mode" => {
                    if let Some(m) = EasterEggMode::parse(val) {
                        cfg.easter_egg_mode = m;
                    }
                }
                "easter_egg_index" => {
                    if let Ok(n) = val.parse::<u8>() {
                        cfg.easter_egg_index = n;
                    }
                }
                "custom_easter_egg" => {
                    cfg.set_custom_easter_egg(val.trim_matches('"'));
                }
                "wallpaper" => {
                    cfg.set_wallpaper(val.trim_matches('"'));
                }
                "wallpaper_dim" => {
                    if let Ok(n) = val.parse::<u8>() {
                        cfg.wallpaper_dim = n.min(90);
                    }
                }
                "ascii_bg" => {
                    cfg.set_ascii_bg(val.trim_matches('"'));
                }
                "ascii_opacity" => {
                    if let Ok(n) = val.parse::<u8>() {
                        cfg.ascii_opacity = n.min(100);
                    }
                }
                "default_entry" => {
                    cfg.set_default_entry(val.trim_matches('"'));
                }
                _ => {}
            }
        }
        if in_entry {
            cfg.push_custom_entry(pending);
        }
        cfg
    }

    /// Serializes the config into a fixed-size UTF-8 buffer without heap allocation.
    pub fn serialize(&self, out: &mut [u8]) -> usize {
        let mut w = SliceWriter { buf: out, pos: 0 };
        let _ = writeln!(w, "# LarpBoot Configuration (larpOS)");
        let _ = writeln!(
            w,
            "# Edit in ~/.config/larpos/config.toml, in-bootloader, or with larpboot-customizer."
        );
        let _ = writeln!(w);
        let _ = writeln!(w, "preset = \"{}\"", self.preset.as_str());
        let _ = write_color(&mut w, "bg", self.bg);
        let _ = write_color(&mut w, "panel_bg", self.panel_bg);
        let _ = write_color(&mut w, "fg", self.fg);
        let _ = write_color(&mut w, "muted", self.muted);
        let _ = write_color(&mut w, "accent", self.accent);
        let _ = write_color(&mut w, "accent_fg", self.accent_fg);
        let _ = write_color(&mut w, "border", self.border);
        let _ = writeln!(w, "selection_style = \"{}\"", self.selection_style.as_str());
        let _ = writeln!(w, "nav_behavior = \"{}\"", self.nav_behavior.as_str());
        let _ = writeln!(w, "timeout_secs = {}", self.timeout_secs);
        let _ = writeln!(w, "animation_speed = {}", self.animation_speed);
        let _ = writeln!(w, "show_border = {}", self.show_border);
        let _ = writeln!(w, "show_kernel_logs = {}", self.show_kernel_logs);
        let _ = writeln!(w, "easter_egg_mode = \"{}\"", self.easter_egg_mode.as_str());
        let _ = writeln!(w, "easter_egg_index = {}", self.easter_egg_index);
        let _ = writeln!(
            w,
            "custom_easter_egg = \"{}\"",
            self.custom_easter_egg_str()
        );
        let _ = writeln!(w, "wallpaper = \"{}\"", self.wallpaper_str());
        let _ = writeln!(w, "wallpaper_dim = {}", self.wallpaper_dim);
        let _ = writeln!(w, "ascii_bg = \"{}\"", self.ascii_bg_str());
        let _ = writeln!(w, "ascii_opacity = {}", self.ascii_opacity);
        let _ = writeln!(w, "default_entry = \"{}\"", self.default_entry_str());
        for entry in self.custom_entries_slice() {
            let _ = writeln!(w);
            let _ = writeln!(w, "[[entry]]");
            let _ = writeln!(w, "title = \"{}\"", entry.title_str());
            let _ = writeln!(w, "path = \"{}\"", entry.path_str());
        }
        w.pos
    }
}

fn parse_bool(s: &str) -> Option<bool> {
    match s.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn write_color(w: &mut SliceWriter<'_>, key: &str, color: Color) -> fmt::Result {
    write!(w, "{} = \"", key)?;
    color.write_hex(w)?;
    writeln!(w, "\"")
}

struct SliceWriter<'a> {
    buf: &'a mut [u8],
    pos: usize,
}

impl Write for SliceWriter<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let remaining = self.buf.len().saturating_sub(self.pos);
        let n = bytes.len().min(remaining);
        self.buf[self.pos..self.pos + n].copy_from_slice(&bytes[..n]);
        self.pos += n;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_config() {
        let mut cfg = LarpBootConfig::from_preset(ThemePreset::CyberNeon);
        cfg.timeout_secs = 12;
        cfg.nav_behavior = NavBehavior::Clamp;
        cfg.easter_egg_mode = EasterEggMode::Sequential;
        cfg.set_custom_easter_egg("Loading the greatness...");
        cfg.set_wallpaper("wallpaper.bmp");
        cfg.wallpaper_dim = 45;
        cfg.set_ascii_bg("cyber-grid.txt");
        cfg.ascii_opacity = 65;
        cfg.set_default_entry("Arch Linux");
        assert!(cfg.push_custom_entry(CustomEntry::new("Arch Linux", "\\EFI\\arch\\grubx64.efi")));
        assert!(cfg.push_custom_entry(CustomEntry::new(
            "Windows 11",
            "/EFI/Microsoft/Boot/bootmgfw.efi"
        )));

        let mut buf = [0u8; MAX_CONFIG_SERIALIZE_LEN];
        let len = cfg.serialize(&mut buf);
        let text = core::str::from_utf8(&buf[..len]).unwrap();
        let parsed = LarpBootConfig::parse(text);
        assert_eq!(cfg, parsed);
        assert_eq!(
            parsed.custom_entries_slice()[1].path_str(),
            "\\EFI\\Microsoft\\Boot\\bootmgfw.efi"
        );
    }

    #[test]
    fn custom_entries_skip_incomplete_and_cap_limit() {
        let src = r#"
default_entry = "NixOS"

[[entry]]
title = "Missing Path"

[[entry]]
title = "NixOS"
path = "/EFI/systemd/systemd-bootx64.efi"

[[entry]]
path = "/EFI/no-title.efi"
"#;
        let cfg = LarpBootConfig::parse(src);
        assert_eq!(cfg.default_entry_str(), "NixOS");
        assert_eq!(cfg.custom_entries_slice().len(), 1);
        assert_eq!(cfg.custom_entries_slice()[0].title_str(), "NixOS");
        assert_eq!(
            cfg.custom_entries_slice()[0].path_str(),
            "\\EFI\\systemd\\systemd-bootx64.efi"
        );
    }

    #[test]
    fn malformed_config_never_panics() {
        let garbage = "???\nbg = not-a-color\ntimeout_secs = 999\nanimation_speed = 0\nascii_opacity = 250\nunknown = 123\n";
        let cfg = LarpBootConfig::parse(garbage);
        assert_eq!(cfg.bg, LarpBootConfig::default().bg);
        assert_eq!(cfg.timeout_secs, 8);
        assert_eq!(cfg.animation_speed, 1);
        assert_eq!(cfg.ascii_opacity, 100);
    }

    #[test]
    fn color_hex_parse() {
        assert_eq!(
            Color::parse_hex("#58A6FF"),
            Some(Color::rgb(0x58, 0xA6, 0xFF))
        );
        assert_eq!(Color::parse_hex("invalid"), None);
    }
}
