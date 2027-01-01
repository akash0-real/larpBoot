use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};
use fatfs::{FileSystem, FsOptions};
use larpboot_common::{
    Color, DEFAULT_EASTER_EGGS, EasterEggMode, LarpBootConfig, MAX_CONFIG_SERIALIZE_LEN,
    NavBehavior, SelectionStyle, ThemePreset,
};

const PREVIEW_ENTRIES: &[(&str, &str)] = &[
    ("larpOS", "Boot \\EFI\\LarpBoot\\kernel.elf"),
    ("Linux", "Detected EFI bootloader on ESP"),
    (
        "Windows Boot Manager",
        "Detected \\EFI\\Microsoft\\Boot\\bootmgfw.efi",
    ),
    (
        "Memory Test (RAM Diagnostic)",
        "Inspect UEFI memory map & run 4 MiB pattern check",
    ),
    (
        "UEFI Firmware Settings",
        "Reboot directly into system BIOS / UEFI setup",
    ),
    (
        "Customize your bootloader",
        "Themes, colors, button interaction & boot Easter eggs",
    ),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum PreviewMode {
    BootMenu,
    BootLog,
}

struct CustomizerApp {
    config: LarpBootConfig,
    custom_egg_input: String,
    wallpaper_input: String,
    ascii_bg_input: String,
    default_entry_input: String,
    ascii_preview_art: String,
    target_path: String,
    selected_idx: usize,
    preview_mode: PreviewMode,
    status: String,
}

fn load_preview_ascii_art() -> String {
    if let Some(cfg_path) = default_user_config_path()
        && let Some(dir) = cfg_path.parent()
        && let Ok(art) = fs::read_to_string(dir.join("ascii.txt"))
    {
        return art;
    }
    fs::read_to_string("ascii/default.txt").unwrap_or_default()
}

fn default_user_config_path() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("larpos").join("config.toml"));
    }
    std::env::var("HOME").ok().map(|h| {
        PathBuf::from(h)
            .join(".config")
            .join("larpos")
            .join("config.toml")
    })
}

impl Default for CustomizerApp {
    fn default() -> Self {
        let user_cfg = default_user_config_path();
        let default_path = if let Some(ref p) = user_cfg
            && p.exists()
        {
            p.display().to_string()
        } else if Path::new("target/larpos-uefi.img").exists() {
            "target/larpos-uefi.img".to_string()
        } else if Path::new("/boot/efi/EFI/LarpBoot/config.toml").exists() {
            "/boot/efi/EFI/LarpBoot/config.toml".to_string()
        } else if let Some(p) = user_cfg {
            p.display().to_string()
        } else {
            "config.toml".to_string()
        };

        let default_cfg = LarpBootConfig::default();
        let mut app = Self {
            ascii_bg_input: default_cfg.ascii_bg_str().to_string(),
            default_entry_input: default_cfg.default_entry_str().to_string(),
            ascii_preview_art: load_preview_ascii_art(),
            config: default_cfg,
            custom_egg_input: String::new(),
            wallpaper_input: String::new(),
            target_path: default_path,
            selected_idx: 0,
            preview_mode: PreviewMode::BootMenu,
            status: "Ready. Edit settings or click Load / Save.".to_string(),
        };
        if Path::new(&app.target_path).exists() {
            app.load_from_target();
        }
        app
    }
}

impl CustomizerApp {
    fn load_from_target(&mut self) {
        let path = Path::new(&self.target_path);
        let result = if is_disk_image(path) {
            read_config_from_image(path)
        } else {
            fs::read_to_string(path).map_err(|e| format!("Read failed: {e}"))
        };

        match result {
            Ok(text) => {
                self.config = LarpBootConfig::parse(&text);
                self.custom_egg_input = self.config.custom_easter_egg_str().to_string();
                self.wallpaper_input = self.config.wallpaper_str().to_string();
                self.ascii_bg_input = self.config.ascii_bg_str().to_string();
                self.default_entry_input = self.config.default_entry_str().to_string();
                self.status = format!("Loaded config from {}", self.target_path);
            }
            Err(err) => {
                self.status = err;
            }
        }
    }

    fn save_to_target(&mut self) {
        self.config.set_custom_easter_egg(&self.custom_egg_input);
        self.config.set_wallpaper(&self.wallpaper_input);
        self.config.set_ascii_bg(&self.ascii_bg_input);
        self.config.set_default_entry(&self.default_entry_input);
        let mut buf = [0u8; MAX_CONFIG_SERIALIZE_LEN];
        let len = self.config.serialize(&mut buf);
        let bytes = &buf[..len];

        let path = Path::new(&self.target_path);
        let result = if is_disk_image(path) {
            write_config_to_image(path, bytes)
        } else {
            if let Some(parent) = path.parent()
                && !parent.as_os_str().is_empty()
            {
                let _ = fs::create_dir_all(parent);
            }
            fs::write(path, bytes).map_err(|e| format!("Write failed: {e}"))
        };

        match result {
            Ok(()) => self.status = format!("Saved config to {}", self.target_path),
            Err(err) => self.status = err,
        }
    }
}

impl eframe::App for CustomizerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.preview_mode == PreviewMode::BootMenu && !ctx.egui_wants_keyboard_input() {
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                self.selected_idx = move_idx(
                    self.selected_idx,
                    PREVIEW_ENTRIES.len(),
                    -1,
                    self.config.nav_behavior,
                );
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                self.selected_idx = move_idx(
                    self.selected_idx,
                    PREVIEW_ENTRIES.len(),
                    1,
                    self.config.nav_behavior,
                );
            }
        }

        egui::Panel::top("top_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("LarpBoot Customizer");
                ui.separator();
                ui.label("Target (.toml or .img):");
                ui.add(egui::TextEdit::singleline(&mut self.target_path).desired_width(300.0));
                if ui.button("Load").clicked() {
                    self.load_from_target();
                }
                if ui.button("Save").clicked() {
                    self.save_to_target();
                }
                if ui.button("Reset").clicked() {
                    self.config = LarpBootConfig::default();
                    self.custom_egg_input.clear();
                    self.wallpaper_input.clear();
                    self.ascii_bg_input = self.config.ascii_bg_str().to_string();
                    self.default_entry_input.clear();
                    self.status = "Reset to Larp Night defaults.".to_string();
                }
            });
        });

        egui::Panel::bottom("status_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.status);
            });
        });

        egui::Panel::left("controls")
            .default_size(330.0)
            .resizable(true)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("Appearance");
                    ui.add_space(4.0);

                    ui.horizontal_wrapped(|ui| {
                        for preset in ThemePreset::ALL {
                            let selected = self.config.preset == preset;
                            if ui.selectable_label(selected, preset.label()).clicked() {
                                self.config.apply_preset_colors(preset);
                            }
                        }
                    });

                    ui.add_space(8.0);
                    color_row(ui, "Background", &mut self.config.bg);
                    color_row(ui, "Menu Panel", &mut self.config.panel_bg);
                    color_row(ui, "Text", &mut self.config.fg);
                    color_row(ui, "Muted Text", &mut self.config.muted);
                    color_row(ui, "Accent", &mut self.config.accent);
                    color_row(ui, "Accent Text", &mut self.config.accent_fg);
                    color_row(ui, "Border", &mut self.config.border);

                    ui.separator();
                    ui.heading("Wallpaper (~/.config/larpos)");
                    ui.add_space(4.0);
                    ui.label("BMP filename on ESP (e.g. wallpaper.bmp):");
                    if ui.text_edit_singleline(&mut self.wallpaper_input).changed() {
                        self.config.set_wallpaper(&self.wallpaper_input);
                    }
                    let mut dim = self.config.wallpaper_dim as u32;
                    ui.add(egui::Slider::new(&mut dim, 0..=90).text("Wallpaper dim %"));
                    self.config.wallpaper_dim = dim as u8;

                    ui.separator();
                    ui.heading("ASCII Background");
                    ui.add_space(4.0);
                    ui.label("ASCII filename on ESP (blank disables):");
                    if ui.text_edit_singleline(&mut self.ascii_bg_input).changed() {
                        self.config.set_ascii_bg(&self.ascii_bg_input);
                    }
                    let mut ascii_op = self.config.ascii_opacity as u32;
                    ui.add(egui::Slider::new(&mut ascii_op, 0..=100).text("ASCII opacity %"));
                    self.config.ascii_opacity = ascii_op as u8;

                    ui.separator();
                    ui.heading("Buttons & Interaction");
                    ui.add_space(4.0);

                    egui::ComboBox::from_label("Selection Style")
                        .selected_text(self.config.selection_style.label())
                        .show_ui(ui, |ui| {
                            for style in SelectionStyle::ALL {
                                ui.selectable_value(
                                    &mut self.config.selection_style,
                                    style,
                                    style.label(),
                                );
                            }
                        });

                    ui.horizontal(|ui| {
                        ui.label("Navigation:");
                        ui.radio_value(
                            &mut self.config.nav_behavior,
                            NavBehavior::Wrap,
                            "Wrap Around",
                        );
                        ui.radio_value(
                            &mut self.config.nav_behavior,
                            NavBehavior::Clamp,
                            "Stop at Edges",
                        );
                    });

                    ui.checkbox(&mut self.config.show_border, "Show frame border");

                    let mut timeout = self.config.timeout_secs as u32;
                    ui.add(egui::Slider::new(&mut timeout, 0..=30).text("Timeout (0 = off)"));
                    self.config.timeout_secs = timeout as u8;

                    ui.label("Default OS entry (exact or prefix, optional):");
                    if ui
                        .text_edit_singleline(&mut self.default_entry_input)
                        .changed()
                    {
                        self.config.set_default_entry(&self.default_entry_input);
                    }

                    let mut speed = self.config.animation_speed as u32;
                    ui.add(egui::Slider::new(&mut speed, 1..=5).text("Boot pace"));
                    self.config.animation_speed = speed as u8;

                    ui.separator();
                    ui.heading("Boot Logs & Easter Eggs");
                    ui.add_space(4.0);

                    ui.checkbox(&mut self.config.show_kernel_logs, "Show kernel boot logs");

                    ui.horizontal(|ui| {
                        ui.label("Easter eggs:");
                        ui.radio_value(
                            &mut self.config.easter_egg_mode,
                            EasterEggMode::Random,
                            "Random",
                        );
                        ui.radio_value(
                            &mut self.config.easter_egg_mode,
                            EasterEggMode::Sequential,
                            "Sequential",
                        );
                        ui.radio_value(&mut self.config.easter_egg_mode, EasterEggMode::Off, "Off");
                    });

                    ui.label("Custom Easter egg line (optional):");
                    if ui
                        .text_edit_singleline(&mut self.custom_egg_input)
                        .changed()
                    {
                        self.config.set_custom_easter_egg(&self.custom_egg_input);
                    }
                    ui.horizontal_wrapped(|ui| {
                        for sample in DEFAULT_EASTER_EGGS.iter().take(3) {
                            if ui.small_button(*sample).clicked() {
                                self.custom_egg_input = (*sample).to_string();
                                self.config.set_custom_easter_egg(sample);
                            }
                        }
                    });
                });
            });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(
                    &mut self.preview_mode,
                    PreviewMode::BootMenu,
                    "Boot Menu Preview",
                );
                ui.selectable_value(
                    &mut self.preview_mode,
                    PreviewMode::BootLog,
                    "Boot Logs & Easter Egg Preview",
                );
                ui.label("  (Tip: click rows or press Up/Down arrows)");
            });
            ui.add_space(8.0);

            let avail = ui.available_size();
            let (rect, _) = ui.allocate_exact_size(avail, egui::Sense::hover());

            match self.preview_mode {
                PreviewMode::BootMenu => self.draw_menu_preview(ui, rect),
                PreviewMode::BootLog => self.draw_bootlog_preview(ui, rect),
            }
        });
    }
}

impl CustomizerApp {
    fn draw_menu_preview(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter_at(rect);
        let cfg = &self.config;

        painter.rect_filled(rect, CornerRadius::same(6), to_color32(cfg.bg));

        let show_ascii = !self.ascii_preview_art.is_empty()
            && !cfg.ascii_bg_str().is_empty()
            && cfg.ascii_opacity > 0;
        if show_ascii {
            let lines: Vec<&str> = self.ascii_preview_art.lines().collect();
            let row_count = lines.len().max(1);
            let line_h = 10.0_f32;
            let total_h = row_count as f32 * line_h;
            let start_y = rect.center().y - total_h / 2.0;
            let alpha = ((cfg.ascii_opacity.min(100) as u16 * 255) / 100) as u8;
            let denom = row_count.saturating_sub(1).max(1);

            for (idx, line) in lines.iter().enumerate() {
                let y = start_y + idx as f32 * line_h;
                if y < rect.top() || y > rect.bottom() - line_h {
                    continue;
                }
                let grad_t = ((idx * 255) / denom) as u8;
                let tint = blend_color(cfg.accent, cfg.muted, grad_t);
                let col = blend_color32(cfg.bg, tint, alpha);
                painter.text(
                    Pos2::new(rect.center().x, y),
                    egui::Align2::CENTER_TOP,
                    *line,
                    egui::FontId::monospace(8.5),
                    col,
                );
            }
        }

        let box_w = (rect.width() - 64.0).min(640.0);
        let box_h = (rect.height() - 88.0).min(430.0);
        let box_rect = Rect::from_center_size(rect.center(), Vec2::new(box_w, box_h));

        painter.text(
            Pos2::new(box_rect.center().x, box_rect.top() - 18.0),
            egui::Align2::CENTER_CENTER,
            "LarpBoot v0.1  |  larpOS Boot Manager",
            egui::FontId::monospace(15.0),
            to_color32(cfg.accent),
        );

        let panel_fill = if show_ascii {
            Color32::from_rgba_unmultiplied(cfg.panel_bg.r, cfg.panel_bg.g, cfg.panel_bg.b, 224)
        } else {
            to_color32(cfg.panel_bg)
        };
        painter.rect_filled(box_rect, CornerRadius::ZERO, panel_fill);
        if cfg.show_border {
            painter.rect_stroke(
                box_rect,
                CornerRadius::ZERO,
                Stroke::new(2.0_f32, to_color32(cfg.border)),
                StrokeKind::Inside,
            );
        }

        let row_x = box_rect.left() + 18.0;
        let row_w = box_rect.width() - 36.0;
        let row_h = 48.0;
        let mut ry = box_rect.top() + 18.0;

        for (idx, (title, subtitle)) in PREVIEW_ENTRIES.iter().enumerate() {
            let is_last = idx + 1 == PREVIEW_ENTRIES.len();
            if is_last {
                painter.line_segment(
                    [
                        Pos2::new(row_x, ry - 4.0),
                        Pos2::new(row_x + row_w, ry - 4.0),
                    ],
                    Stroke::new(1.0_f32, to_color32(cfg.border)),
                );
                ry += 6.0;
            }

            let row_rect = Rect::from_min_size(Pos2::new(row_x, ry), Vec2::new(row_w, row_h));
            let row_resp = ui.interact(
                row_rect,
                ui.make_persistent_id(("preview_row", idx)),
                egui::Sense::click(),
            );
            if row_resp.clicked() {
                self.selected_idx = idx;
            }

            let is_sel = idx == self.selected_idx;
            if is_sel {
                match cfg.selection_style {
                    SelectionStyle::SolidBar => {
                        painter.rect_filled(row_rect, CornerRadius::ZERO, to_color32(cfg.accent));
                    }
                    SelectionStyle::Pill => {
                        painter.rect_filled(
                            row_rect,
                            CornerRadius::same(8),
                            to_color32(cfg.accent),
                        );
                    }
                    SelectionStyle::Underline => {
                        let tint = blend_color32(cfg.panel_bg, cfg.accent, 42);
                        painter.rect_filled(row_rect, CornerRadius::ZERO, tint);
                        let line_rect = Rect::from_min_size(
                            Pos2::new(row_rect.left(), row_rect.bottom() - 3.0),
                            Vec2::new(row_rect.width(), 3.0),
                        );
                        painter.rect_filled(line_rect, CornerRadius::ZERO, to_color32(cfg.accent));
                    }
                    SelectionStyle::OutlineGlow => {
                        let fill = blend_color32(cfg.panel_bg, cfg.accent, 32);
                        let outer = blend_color32(cfg.panel_bg, cfg.accent, 96);
                        painter.rect_filled(row_rect, CornerRadius::ZERO, fill);
                        painter.rect_stroke(
                            row_rect.expand(2.0),
                            CornerRadius::ZERO,
                            Stroke::new(2.0_f32, outer),
                            StrokeKind::Outside,
                        );
                        painter.rect_stroke(
                            row_rect,
                            CornerRadius::ZERO,
                            Stroke::new(2.0_f32, to_color32(cfg.accent)),
                            StrokeKind::Inside,
                        );
                    }
                }
            }

            let solid_sel = is_sel
                && matches!(
                    cfg.selection_style,
                    SelectionStyle::SolidBar | SelectionStyle::Pill
                );
            let title_col = if solid_sel {
                to_color32(cfg.accent_fg)
            } else if is_sel {
                to_color32(cfg.accent)
            } else {
                to_color32(cfg.fg)
            };
            let sub_col = if solid_sel {
                to_color32(cfg.accent_fg)
            } else {
                to_color32(cfg.muted)
            };

            let prefix = if is_sel { "> " } else { "  " };
            painter.text(
                Pos2::new(row_rect.left() + 12.0, row_rect.top() + 14.0),
                egui::Align2::LEFT_CENTER,
                format!("{prefix}{title}"),
                egui::FontId::monospace(14.0),
                title_col,
            );
            painter.text(
                Pos2::new(row_rect.left() + 30.0, row_rect.top() + 34.0),
                egui::Align2::LEFT_CENTER,
                *subtitle,
                egui::FontId::monospace(11.0),
                sub_col,
            );

            ry += row_h + 6.0;
        }

        let footer = if cfg.timeout_secs > 0 {
            format!(
                "Up/Down: Select  |  Enter: Boot  |  C: Customize  |  Booting in {}s...",
                cfg.timeout_secs
            )
        } else {
            format!(
                "Up/Down: Select  |  Enter: Boot  |  C: Customize  |  Theme: {}",
                cfg.preset.label()
            )
        };
        painter.text(
            Pos2::new(box_rect.center().x, box_rect.bottom() + 16.0),
            egui::Align2::CENTER_CENTER,
            footer,
            egui::FontId::monospace(11.5),
            to_color32(cfg.muted),
        );
    }

    fn draw_bootlog_preview(&self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter_at(rect);
        let cfg = &self.config;
        painter.rect_filled(rect, CornerRadius::same(6), to_color32(cfg.bg));

        let x = rect.left() + 36.0;
        let mut y = rect.top() + 36.0;
        painter.text(
            Pos2::new(x, y),
            egui::Align2::LEFT_CENTER,
            "LarpBoot -> larpOS",
            egui::FontId::monospace(17.0),
            to_color32(cfg.accent),
        );
        y += 22.0;
        painter.line_segment(
            [Pos2::new(x, y), Pos2::new(rect.right() - 36.0, y)],
            Stroke::new(2.0_f32, to_color32(cfg.border)),
        );
        y += 24.0;

        let ok = Color32::from_rgb(63, 185, 80);
        if cfg.show_kernel_logs {
            for line in [
                "Mounted EFI System Partition",
                "Loaded \\EFI\\LarpBoot\\kernel.elf",
            ] {
                painter.text(
                    Pos2::new(x, y),
                    egui::Align2::LEFT_CENTER,
                    "[OK]",
                    egui::FontId::monospace(14.0),
                    ok,
                );
                painter.text(
                    Pos2::new(x + 48.0, y),
                    egui::Align2::LEFT_CENTER,
                    line,
                    egui::FontId::monospace(14.0),
                    to_color32(cfg.fg),
                );
                y += 26.0;
            }
        }

        if let Some(egg) = cfg.pick_easter_egg(0) {
            y += 4.0;
            painter.text(
                Pos2::new(x, y),
                egui::Align2::LEFT_CENTER,
                format!(">> {egg}"),
                egui::FontId::monospace(15.0),
                to_color32(cfg.accent),
            );
            y += 30.0;
        }

        if cfg.show_kernel_logs {
            for line in [
                "Mapped ELF64 kernel segments",
                "Exiting UEFI boot services & jumping to kernel...",
            ] {
                painter.text(
                    Pos2::new(x, y),
                    egui::Align2::LEFT_CENTER,
                    "[OK]",
                    egui::FontId::monospace(14.0),
                    ok,
                );
                painter.text(
                    Pos2::new(x + 48.0, y),
                    egui::Align2::LEFT_CENTER,
                    line,
                    egui::FontId::monospace(14.0),
                    to_color32(cfg.fg),
                );
                y += 26.0;
            }
        }
    }
}

fn color_row(ui: &mut egui::Ui, label: &str, color: &mut Color) {
    ui.horizontal(|ui| {
        let mut rgb = [color.r, color.g, color.b];
        if ui.color_edit_button_srgb(&mut rgb).changed() {
            *color = Color::rgb(rgb[0], rgb[1], rgb[2]);
        }
        ui.label(label);
    });
}

fn to_color32(c: Color) -> Color32 {
    Color32::from_rgb(c.r, c.g, c.b)
}

fn blend_color(a: Color, b: Color, alpha: u8) -> Color {
    let inv = 255u16 - alpha as u16;
    let al = alpha as u16;
    Color::rgb(
        ((a.r as u16 * inv + b.r as u16 * al) / 255) as u8,
        ((a.g as u16 * inv + b.g as u16 * al) / 255) as u8,
        ((a.b as u16 * inv + b.b as u16 * al) / 255) as u8,
    )
}

fn blend_color32(a: Color, b: Color, alpha: u8) -> Color32 {
    to_color32(blend_color(a, b, alpha))
}

fn move_idx(current: usize, len: usize, delta: isize, nav: NavBehavior) -> usize {
    match nav {
        NavBehavior::Wrap => {
            if delta < 0 {
                if current == 0 { len - 1 } else { current - 1 }
            } else {
                (current + 1) % len
            }
        }
        NavBehavior::Clamp => {
            if delta < 0 {
                current.saturating_sub(1)
            } else {
                (current + 1).min(len - 1)
            }
        }
    }
}

fn is_disk_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("img"))
        .unwrap_or(false)
}

fn detect_esp_offset(file: &mut fs::File) -> u64 {
    let mut mbr = [0u8; 512];
    if file.seek(SeekFrom::Start(0)).is_ok()
        && file.read_exact(&mut mbr).is_ok()
        && mbr[510] == 0x55
        && mbr[511] == 0xAA
        && mbr[446 + 4] == 0xEF
    {
        let start_lba = u32::from_le_bytes([mbr[454], mbr[455], mbr[456], mbr[457]]);
        if start_lba > 0 {
            return (start_lba as u64) * 512;
        }
    }
    0
}

struct OffsetSlice<T> {
    inner: T,
    base: u64,
    pos: u64,
}

impl<T: Read + Seek> Read for OffsetSlice<T> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.inner.seek(SeekFrom::Start(self.base + self.pos))?;
        let n = self.inner.read(buf)?;
        self.pos += n as u64;
        Ok(n)
    }
}

impl<T: Write + Seek> Write for OffsetSlice<T> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.inner.seek(SeekFrom::Start(self.base + self.pos))?;
        let n = self.inner.write(buf)?;
        self.pos += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

impl<T: Seek> Seek for OffsetSlice<T> {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        let new_pos = match pos {
            SeekFrom::Start(o) => o,
            SeekFrom::Current(d) => self.pos.saturating_add_signed(d),
            SeekFrom::End(_) => {
                let end = self.inner.seek(pos)?;
                end.saturating_sub(self.base)
            }
        };
        self.pos = new_pos;
        Ok(self.pos)
    }
}

fn read_config_from_image(path: &Path) -> Result<String, String> {
    let mut file = OpenOptions::new()
        .read(true)
        .open(path)
        .map_err(|e| format!("Failed to open image: {e}"))?;
    let base = detect_esp_offset(&mut file);
    let slice = OffsetSlice {
        inner: file,
        base,
        pos: 0,
    };
    let fs = FileSystem::new(slice, FsOptions::new())
        .map_err(|e| format!("Not a valid FAT32 image: {e}"))?;
    let mut cfg_file = fs
        .root_dir()
        .open_file("EFI/LarpBoot/config.toml")
        .map_err(|e| format!("EFI/LarpBoot/config.toml not found in image: {e}"))?;
    let mut text = String::new();
    cfg_file
        .read_to_string(&mut text)
        .map_err(|e| format!("Failed reading config from image: {e}"))?;
    Ok(text)
}

fn write_config_to_image(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|e| format!("Failed to open image for writing: {e}"))?;
    let base = detect_esp_offset(&mut file);
    let slice = OffsetSlice {
        inner: file,
        base,
        pos: 0,
    };
    let fs = FileSystem::new(slice, FsOptions::new())
        .map_err(|e| format!("Not a valid FAT32 image: {e}"))?;
    let root = fs.root_dir();
    let efi = root
        .create_dir("EFI")
        .map_err(|e| format!("Failed to access /EFI: {e}"))?;
    let larpboot = efi
        .create_dir("LarpBoot")
        .map_err(|e| format!("Failed to access /EFI/LarpBoot: {e}"))?;
    let mut cfg_file = larpboot
        .create_file("config.toml")
        .map_err(|e| format!("Failed to create config.toml: {e}"))?;
    cfg_file
        .seek(SeekFrom::Start(0))
        .map_err(|e| format!("Seek failed: {e}"))?;
    cfg_file
        .truncate()
        .map_err(|e| format!("Truncate failed: {e}"))?;
    cfg_file
        .write_all(bytes)
        .map_err(|e| format!("Write failed: {e}"))?;
    cfg_file.flush().map_err(|e| format!("Flush failed: {e}"))?;
    Ok(())
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1080.0, 700.0])
            .with_min_inner_size([860.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "LarpBoot Customizer (larpOS)",
        options,
        Box::new(|_cc| Ok(Box::new(CustomizerApp::default()))),
    )
}
