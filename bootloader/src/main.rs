#![no_std]
#![no_main]

extern crate alloc;

mod config_io;
mod customizer_ui;
mod elf_loader;
mod entries;
mod gfx;
mod memtest;

use alloc::format;
use larpboot_common::{LarpBootConfig, NavBehavior, SelectionStyle};
use uefi::boot;
use uefi::proto::console::gop::GraphicsOutput;
use uefi::proto::console::text::{Input, Key, ScanCode};
use uefi::{Status, entry};

use crate::config_io::{load_ascii_bg, load_config, load_wallpaper_bytes};
use crate::customizer_ui::run_customizer;
use crate::elf_loader::boot_larp_os;
use crate::entries::{
    BootEntry, EntryAction, chainload_efi, discover_entries, reboot_to_uefi_settings,
    resolve_default_entry,
};
use crate::gfx::Canvas;
use crate::memtest::{run_memtest, wait_any_key};

const POLL_INTERVAL_US: usize = 10_000; // 10ms polling -> snappy zero-lag input
const TICKS_PER_SEC: u32 = 100;

#[entry]
fn main() -> Status {
    uefi::helpers::init().ok();

    let mut config = load_config();
    let entries = discover_entries(&config);

    let gop_handle = match boot::get_handle_for_protocol::<GraphicsOutput>() {
        Ok(h) => h,
        Err(_) => return Status::UNSUPPORTED,
    };
    let mut gop = match boot::open_protocol_exclusive::<GraphicsOutput>(gop_handle) {
        Ok(g) => g,
        Err(_) => return Status::UNSUPPORTED,
    };

    let mut canvas = Canvas::from_gop(&mut gop);
    drop(gop);

    if let Some(bmp) = load_wallpaper_bytes(&config) {
        canvas.load_wallpaper_bmp(&bmp, config.wallpaper_dim);
    }
    if !canvas.has_bmp_wallpaper() {
        let ascii = load_ascii_bg(&config);
        canvas.set_ascii_art(
            ascii,
            config.bg,
            config.accent,
            config.muted,
            config.ascii_opacity,
        );
    }

    let input_handle = match boot::get_handle_for_protocol::<Input>() {
        Ok(h) => h,
        Err(_) => return Status::UNSUPPORTED,
    };

    let mut selected: usize = resolve_default_entry(&entries, config.default_entry_str());
    let mut scroll_offset: usize = 0;
    let mut timeout_ticks: Option<u32> = if config.timeout_secs > 0 {
        Some((config.timeout_secs as u32) * TICKS_PER_SEC)
    } else {
        None
    };
    let mut notice: Option<&'static str> = None;
    let mut last_rendered_secs: Option<u32> = None;
    let mut needs_redraw = true;
    let mut full_redraw = true;

    loop {
        let secs_left = timeout_ticks.map(|t| t.div_ceil(TICKS_PER_SEC));
        if secs_left != last_rendered_secs {
            needs_redraw = true;
            last_rendered_secs = secs_left;
        }

        if needs_redraw {
            render_menu(
                &mut canvas,
                &config,
                &entries,
                selected,
                &mut scroll_offset,
                secs_left,
                notice,
                full_redraw,
            );
            needs_redraw = false;
            full_redraw = false;
        }

        let key = boot::open_protocol_exclusive::<Input>(input_handle)
            .ok()
            .and_then(|mut input| input.read_key().ok().flatten());

        if let Some(key) = key {
            timeout_ticks = None;
            notice = None;
            needs_redraw = true;
            match key {
                Key::Special(ScanCode::UP) => {
                    selected = move_selection(selected, entries.len(), -1, config.nav_behavior);
                }
                Key::Special(ScanCode::DOWN) => {
                    selected = move_selection(selected, entries.len(), 1, config.nav_behavior);
                }
                Key::Printable(ch) => {
                    let c = char::from(ch);
                    if c == '\r' || c == '\n' {
                        notice = execute_entry(&mut canvas, &mut config, &entries[selected]);
                        full_redraw = true;
                    } else if c == 'c' || c == 'C' {
                        run_customizer(&mut canvas, &mut config);
                        full_redraw = true;
                    }
                }
                _ => {}
            }
        }

        if let Some(ref mut ticks) = timeout_ticks {
            if *ticks == 0 {
                timeout_ticks = None;
                notice = execute_entry(&mut canvas, &mut config, &entries[selected]);
                needs_redraw = true;
                full_redraw = true;
            } else {
                *ticks -= 1;
            }
        }

        boot::stall(POLL_INTERVAL_US);
    }
}

fn move_selection(current: usize, len: usize, delta: isize, nav: NavBehavior) -> usize {
    if len == 0 {
        return 0;
    }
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

fn execute_entry(
    canvas: &mut Canvas,
    config: &mut LarpBootConfig,
    entry: &BootEntry,
) -> Option<&'static str> {
    match entry.action {
        EntryAction::BootLarpOs => match boot_larp_os(canvas, config) {
            Ok(_) => None,
            Err(msg) => {
                show_error_screen(canvas, config, "Failed to boot larpOS", msg);
                Some(msg)
            }
        },
        EntryAction::ChainloadEfi {
            ref path,
            fs_handle,
        } => {
            if fs_handle.is_none() {
                return Some("Not found on this EFI partition");
            }
            match chainload_efi(path, fs_handle) {
                Ok(()) => None,
                Err(msg) => {
                    show_error_screen(canvas, config, "Chainload failed", msg);
                    Some(msg)
                }
            }
        }
        EntryAction::MemoryTest => {
            run_memtest(canvas, config);
            None
        }
        EntryAction::UefiSettings => reboot_to_uefi_settings().err(),
        EntryAction::Customize => {
            run_customizer(canvas, config);
            None
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_menu(
    canvas: &mut Canvas,
    config: &LarpBootConfig,
    entries: &[BootEntry],
    selected: usize,
    scroll_offset: &mut usize,
    secs_left: Option<u32>,
    notice: Option<&str>,
    full_redraw: bool,
) {
    let box_w = canvas.width.saturating_sub(120).min(780);
    let box_h = canvas.height.saturating_sub(110).min(520);
    let bx = (canvas.width.saturating_sub(box_w)) / 2;
    let by = (canvas.height.saturating_sub(box_h)) / 2;

    if full_redraw {
        canvas.clear_background(config.bg);
        canvas.draw_text_centered(
            canvas.width / 2,
            by.saturating_sub(36),
            "LarpBoot v0.1  |  larpOS Boot Manager",
            2,
            config.accent,
        );
    }

    if canvas.has_wallpaper() {
        canvas.fill_rect_translucent(bx, by, box_w, box_h, config.panel_bg, 205);
    } else {
        canvas.fill_rect(bx, by, box_w, box_h, config.panel_bg);
    }
    if config.show_border {
        canvas.draw_rect(bx, by, box_w, box_h, 2, config.border);
    }

    let pad_x = 24;
    let row_x = bx + pad_x;
    let row_w = box_w.saturating_sub(pad_x * 2);
    let row_h = 54;
    let row_stride = row_h + 8;
    let max_visible = (box_h.saturating_sub(48) / row_stride).max(1);

    if selected < *scroll_offset {
        *scroll_offset = selected;
    } else if selected >= *scroll_offset + max_visible {
        *scroll_offset = selected + 1 - max_visible;
    }
    let visible_start = (*scroll_offset).min(entries.len().saturating_sub(1));
    let visible_end = (visible_start + max_visible).min(entries.len());

    if visible_start > 0 {
        canvas.draw_text_centered(
            canvas.width / 2,
            by + 8,
            "^ more entries ^",
            1,
            config.muted,
        );
    }

    let mut ry = by + 24;

    for (idx, entry) in entries
        .iter()
        .enumerate()
        .take(visible_end)
        .skip(visible_start)
    {
        let is_sel = idx == selected;
        let is_last = idx + 1 == entries.len();

        if is_last && idx > visible_start {
            canvas.fill_rect(row_x, ry - 6, row_w, 1, config.border);
            ry += 6;
        }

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

        let solid_sel = is_sel
            && matches!(
                config.selection_style,
                SelectionStyle::SolidBar | SelectionStyle::Pill
            );
        let title_color = if solid_sel {
            config.accent_fg
        } else if is_sel {
            config.accent
        } else {
            config.fg
        };
        let sub_color = if solid_sel {
            config.accent_fg
        } else {
            config.muted
        };

        let prefix = if is_sel { "> " } else { "  " };
        canvas.draw_text(row_x + 14, ry + 8, prefix, 2, title_color);
        canvas.draw_text(row_x + 46, ry + 8, &entry.title, 2, title_color);
        canvas.draw_text(row_x + 46, ry + 32, &entry.subtitle, 1, sub_color);

        ry += row_stride;
    }

    if visible_end < entries.len() {
        canvas.draw_text_centered(
            canvas.width / 2,
            by + box_h.saturating_sub(14),
            "v more entries v",
            1,
            config.muted,
        );
    }

    let footer_y = by + box_h + 16;
    if !full_redraw {
        canvas.restore_background_rows(footer_y, 12, config.bg);
    }
    let hint = if let Some(msg) = notice {
        format!("Notice: {}", msg)
    } else if let Some(s) = secs_left {
        format!(
            "Up/Down: Select  |  Enter: Boot  |  C: Customize  |  Booting in {}s...",
            s
        )
    } else {
        format!(
            "Up/Down: Select  |  Enter: Boot  |  C: Customize  |  Theme: {}",
            config.preset.label()
        )
    };
    canvas.draw_text_centered(canvas.width / 2, footer_y, &hint, 1, config.muted);

    canvas.present();
}

fn show_error_screen(canvas: &mut Canvas, config: &LarpBootConfig, title: &str, detail: &str) {
    canvas.clear(config.bg);
    canvas.draw_text(64, 80, title, 2, larpboot_common::Color::rgb(248, 81, 73));
    canvas.draw_text(64, 120, detail, 2, config.fg);
    canvas.draw_text(
        64,
        176,
        "Press any key to return to LarpBoot menu...",
        2,
        config.muted,
    );
    canvas.present();
    wait_any_key();
}
