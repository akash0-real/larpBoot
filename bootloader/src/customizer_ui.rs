use alloc::format;
use alloc::string::String;
use larpboot_common::{Color, LarpBootConfig, SelectionStyle};
use uefi::boot;
use uefi::proto::console::text::{Input, Key, ScanCode};

use crate::config_io::{list_ascii_presets, load_ascii_bg, save_config};
use crate::gfx::Canvas;

const ACCENT_SWATCHES: &[(&str, Color)] = &[
    ("Sky Blue", Color::rgb(88, 166, 255)),
    ("Cyber Mint", Color::rgb(0, 240, 181)),
    ("Solar Amber", Color::rgb(255, 168, 38)),
    ("Crimson Red", Color::rgb(248, 81, 73)),
    ("Violet Pulse", Color::rgb(163, 113, 247)),
    ("Classic Gray", Color::rgb(212, 212, 212)),
];

const BG_SWATCHES: &[(&str, Color)] = &[
    ("Midnight", Color::rgb(13, 17, 23)),
    ("Pure Black", Color::rgb(0, 0, 0)),
    ("Deep Indigo", Color::rgb(10, 8, 22)),
    ("Espresso", Color::rgb(24, 18, 12)),
    ("Paper Light", Color::rgb(244, 241, 234)),
];

const TIMEOUT_OPTIONS: &[u8] = &[0, 3, 5, 8, 15, 30];
const ASCII_OPACITY_OPTIONS: &[u8] = &[0, 20, 40, 60, 80, 100];

const FIELD_COUNT: usize = 11;

/// Opens the live in-bootloader customizer UI.
/// Redraws strictly on keypress so navigation is instant and lag-free.
pub fn run_customizer(canvas: &mut Canvas, config: &mut LarpBootConfig) {
    let mut selected: usize = 0;
    let mut status_msg: &str = "Use Arrows to edit | S: Save to ESP | R: Reset | Esc: Back";
    let ascii_presets = list_ascii_presets();

    let Ok(input_handle) = boot::get_handle_for_protocol::<Input>() else {
        return;
    };

    loop {
        render_customizer(canvas, config, selected, status_msg);

        let key = read_key_blocking(input_handle);
        match key {
            Key::Special(ScanCode::UP) => {
                selected = if selected == 0 {
                    FIELD_COUNT - 1
                } else {
                    selected - 1
                };
            }
            Key::Special(ScanCode::DOWN) => {
                selected = (selected + 1) % FIELD_COUNT;
            }
            Key::Special(ScanCode::LEFT) => {
                adjust_field(config, selected, false, &ascii_presets, canvas);
                status_msg = "Unsaved changes - press S to save to \\EFI\\LarpBoot\\config.toml";
            }
            Key::Special(ScanCode::RIGHT) => {
                adjust_field(config, selected, true, &ascii_presets, canvas);
                status_msg = "Unsaved changes - press S to save to \\EFI\\LarpBoot\\config.toml";
            }
            Key::Special(ScanCode::ESCAPE) => break,
            Key::Printable(ch) => {
                let c = char::from(ch);
                match c {
                    's' | 'S' => match save_config(config) {
                        Ok(()) => status_msg = "Saved to \\EFI\\LarpBoot\\config.toml!",
                        Err(e) => status_msg = e,
                    },
                    'r' | 'R' => {
                        *config = LarpBootConfig::default();
                        let art = load_ascii_bg(config);
                        canvas.set_ascii_art(
                            art,
                            config.bg,
                            config.accent,
                            config.muted,
                            config.ascii_opacity,
                        );
                        status_msg = "Reset to Larp Night defaults (press S to save)";
                    }
                    'q' | 'Q' => break,
                    '\r' | '\n' | ' ' => {
                        adjust_field(config, selected, true, &ascii_presets, canvas);
                        status_msg =
                            "Unsaved changes - press S to save to \\EFI\\LarpBoot\\config.toml";
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

fn adjust_field(
    config: &mut LarpBootConfig,
    field: usize,
    forward: bool,
    ascii_presets: &[String],
    canvas: &mut Canvas,
) {
    match field {
        0 => {
            let next = if forward {
                config.preset.next()
            } else {
                config.preset.prev()
            };
            config.apply_preset_colors(next);
        }
        1 => {
            let idx = ACCENT_SWATCHES
                .iter()
                .position(|(_, c)| *c == config.accent)
                .unwrap_or(0);
            let next = if forward {
                (idx + 1) % ACCENT_SWATCHES.len()
            } else {
                (idx + ACCENT_SWATCHES.len() - 1) % ACCENT_SWATCHES.len()
            };
            config.accent = ACCENT_SWATCHES[next].1;
        }
        2 => {
            let idx = BG_SWATCHES
                .iter()
                .position(|(_, c)| *c == config.bg)
                .unwrap_or(0);
            let next = if forward {
                (idx + 1) % BG_SWATCHES.len()
            } else {
                (idx + BG_SWATCHES.len() - 1) % BG_SWATCHES.len()
            };
            config.bg = BG_SWATCHES[next].1;
        }
        3 => {
            config.selection_style = if forward {
                config.selection_style.next()
            } else {
                config.selection_style.prev()
            };
        }
        4 => {
            config.nav_behavior = config.nav_behavior.toggle();
        }
        5 => {
            config.show_border = !config.show_border;
        }
        6 => {
            let idx = TIMEOUT_OPTIONS
                .iter()
                .position(|&t| t == config.timeout_secs)
                .unwrap_or(3);
            let next = if forward {
                (idx + 1) % TIMEOUT_OPTIONS.len()
            } else {
                (idx + TIMEOUT_OPTIONS.len() - 1) % TIMEOUT_OPTIONS.len()
            };
            config.timeout_secs = TIMEOUT_OPTIONS[next];
        }
        7 => {
            config.show_kernel_logs = !config.show_kernel_logs;
        }
        8 => {
            config.easter_egg_mode = if forward {
                config.easter_egg_mode.next()
            } else {
                config.easter_egg_mode.prev()
            };
        }
        9 => {
            if !ascii_presets.is_empty() {
                let cur = config.ascii_bg_str();
                let idx = ascii_presets
                    .iter()
                    .position(|p| p.eq_ignore_ascii_case(cur))
                    .unwrap_or(0);
                let next = if forward {
                    (idx + 1) % ascii_presets.len()
                } else {
                    (idx + ascii_presets.len() - 1) % ascii_presets.len()
                };
                config.set_ascii_bg(&ascii_presets[next]);
                let art = load_ascii_bg(config);
                canvas.set_ascii_art(
                    art,
                    config.bg,
                    config.accent,
                    config.muted,
                    config.ascii_opacity,
                );
                return;
            }
        }
        10 => {
            let idx = ASCII_OPACITY_OPTIONS
                .iter()
                .position(|&o| o == config.ascii_opacity)
                .unwrap_or(2);
            let next = if forward {
                (idx + 1) % ASCII_OPACITY_OPTIONS.len()
            } else {
                (idx + ASCII_OPACITY_OPTIONS.len() - 1) % ASCII_OPACITY_OPTIONS.len()
            };
            config.ascii_opacity = ASCII_OPACITY_OPTIONS[next];
        }
        _ => {}
    }
    canvas.refresh_ascii_background(config.bg, config.accent, config.muted, config.ascii_opacity);
}

fn render_customizer(
    canvas: &mut Canvas,
    config: &LarpBootConfig,
    selected: usize,
    status_msg: &str,
) {
    canvas.clear_background(config.bg);

    let margin = 36;
    let total_w = canvas.width.saturating_sub(margin * 2);
    let total_h = canvas.height.saturating_sub(margin * 2);
    let bx = margin;
    let by = margin;

    if canvas.has_wallpaper() {
        canvas.fill_rect_translucent(bx, by, total_w, total_h, config.panel_bg, 215);
    } else {
        canvas.fill_rect(bx, by, total_w, total_h, config.panel_bg);
    }
    if config.show_border {
        canvas.draw_rect(bx, by, total_w, total_h, 2, config.border);
    }

    canvas.draw_text(
        bx + 24,
        by + 20,
        "Customize Your Bootloader (larpOS)",
        2,
        config.accent,
    );
    canvas.fill_rect(
        bx + 24,
        by + 48,
        total_w.saturating_sub(48),
        2,
        config.border,
    );

    let accent_name = ACCENT_SWATCHES
        .iter()
        .find(|(_, c)| *c == config.accent)
        .map(|(n, _)| *n)
        .unwrap_or("Custom");
    let bg_name = BG_SWATCHES
        .iter()
        .find(|(_, c)| *c == config.bg)
        .map(|(n, _)| *n)
        .unwrap_or("Custom");
    let timeout_str = if config.timeout_secs == 0 {
        alloc::string::String::from("Off (wait)")
    } else {
        format!("{}s", config.timeout_secs)
    };

    let ascii_art_label = {
        let s = config.ascii_bg_str();
        if s.is_empty() {
            "Off"
        } else {
            s.rsplit('\\').next().unwrap_or(s)
        }
    };
    let ascii_str = if config.ascii_opacity == 0 {
        String::from("Off")
    } else {
        format!("{}%", config.ascii_opacity)
    };

    let rows: [(&str, String); FIELD_COUNT] = [
        ("Theme Preset", format!("< {} >", config.preset.label())),
        ("Accent Color", format!("< {} >", accent_name)),
        ("Background", format!("< {} >", bg_name)),
        (
            "Button Style",
            format!("< {} >", config.selection_style.label()),
        ),
        ("Navigation", format!("< {} >", config.nav_behavior.label())),
        (
            "Frame Border",
            format!("< {} >", if config.show_border { "On" } else { "Off" }),
        ),
        ("Boot Timeout", format!("< {} >", timeout_str)),
        (
            "Kernel Logs",
            format!(
                "< {} >",
                if config.show_kernel_logs {
                    "Show"
                } else {
                    "Minimal"
                }
            ),
        ),
        (
            "Easter Eggs",
            format!("< {} >", config.easter_egg_mode.label()),
        ),
        ("ASCII Preset", format!("< {} >", ascii_art_label)),
        ("ASCII Opacity", format!("< {} >", ascii_str)),
    ];

    let row_x = bx + 28;
    let row_w = total_w.saturating_sub(56);
    let row_h = 28;
    let start_y = by + 60;

    for (idx, (label, val)) in rows.iter().enumerate() {
        let ry = start_y + idx * (row_h + 4);
        let is_sel = idx == selected;
        if is_sel {
            canvas.draw_selection(
                config.selection_style,
                row_x,
                ry,
                row_w,
                row_h,
                config.accent,
                config.panel_bg,
            );
        }

        let use_accent_fg = is_sel
            && matches!(
                config.selection_style,
                SelectionStyle::SolidBar | SelectionStyle::Pill
            );
        let text_color = if use_accent_fg {
            config.accent_fg
        } else {
            config.fg
        };
        let val_color = if use_accent_fg {
            config.accent_fg
        } else {
            config.accent
        };

        canvas.draw_text(row_x + 14, ry + 6, label, 2, text_color);
        let val_x = row_x + row_w.saturating_sub(val.len() * 16 + 18);
        canvas.draw_text(val_x, ry + 6, val, 2, val_color);
    }

    let swatch_y = start_y + FIELD_COUNT * (row_h + 4) + 10;
    if swatch_y + 44 < by + total_h - 36 {
        canvas.draw_text(row_x, swatch_y, "Live Swatch:", 1, config.muted);
        canvas.fill_rect(row_x + 110, swatch_y - 2, 24, 14, config.bg);
        canvas.draw_rect(row_x + 110, swatch_y - 2, 24, 14, 1, config.border);
        canvas.fill_rect(row_x + 144, swatch_y - 2, 24, 14, config.panel_bg);
        canvas.draw_rect(row_x + 144, swatch_y - 2, 24, 14, 1, config.border);
        canvas.fill_rect(row_x + 178, swatch_y - 2, 24, 14, config.accent);
        canvas.fill_rect(row_x + 212, swatch_y - 2, 24, 14, config.fg);
        let wp_status = if canvas.has_bmp_wallpaper() {
            "BG: BMP Wallpaper"
        } else if canvas.has_ascii_bg() {
            "BG: ASCII Art"
        } else {
            "BG: Solid (~/.config/larpos/ascii.txt)"
        };
        canvas.draw_text(row_x + 256, swatch_y, wp_status, 1, config.muted);
    }

    let foot_y = by + total_h - 34;
    canvas.fill_rect(
        bx + 24,
        foot_y - 10,
        total_w.saturating_sub(48),
        1,
        config.border,
    );
    canvas.draw_text(bx + 24, foot_y, status_msg, 1, config.muted);

    canvas.present();
}

fn read_key_blocking(input_handle: uefi::Handle) -> Key {
    loop {
        let key = boot::open_protocol_exclusive::<Input>(input_handle)
            .ok()
            .and_then(|mut input| input.read_key().ok().flatten());
        if let Some(k) = key {
            return k;
        }
        boot::stall(10_000);
    }
}
