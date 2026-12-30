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
use toyboot_common::{NavBehavior, SelectionStyle, ToyBootConfig};
use uefi::boot;
use uefi::proto::console::gop::GraphicsOutput;
use uefi::proto::console::text::{Input, Key, ScanCode};
use uefi::{Status, entry};

use crate::config_io::load_config;
use crate::customizer_ui::run_customizer;
use crate::elf_loader::boot_toy_os;
use crate::entries::{
    BootEntry, EntryAction, chainload_efi, discover_entries, reboot_to_uefi_settings,
};
use crate::gfx::Canvas;
use crate::memtest::{run_memtest, wait_any_key};

#[entry]
fn main() -> Status {
    uefi::helpers::init().ok();

    let mut config = load_config();
    let entries = discover_entries();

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

    let input_handle = match boot::get_handle_for_protocol::<Input>() {
        Ok(h) => h,
        Err(_) => return Status::UNSUPPORTED,
    };

    let mut selected: usize = 0;
    let mut timeout_ticks: Option<u32> = if config.timeout_secs > 0 {
        Some((config.timeout_secs as u32) * 20) // 50ms per tick
    } else {
        None
    };
    let mut notice: Option<&'static str> = None;

    loop {
        let secs_left = timeout_ticks.map(|t| t.div_ceil(20));
        render_menu(&mut canvas, &config, &entries, selected, secs_left, notice);

        let key = boot::open_protocol_exclusive::<Input>(input_handle)
            .ok()
            .and_then(|mut input| input.read_key().ok().flatten());

        if let Some(key) = key {
            timeout_ticks = None; // Any keypress cancels autoboot countdown
            notice = None;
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
                    } else if c == 'c' || c == 'C' {
                        run_customizer(&mut canvas, &mut config);
                    }
                }
                _ => {}
            }
        }

        if let Some(ref mut ticks) = timeout_ticks {
            if *ticks == 0 {
                timeout_ticks = None;
                notice = execute_entry(&mut canvas, &mut config, &entries[selected]);
            } else {
                *ticks -= 1;
            }
        }

        boot::stall(50_000);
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
    config: &mut ToyBootConfig,
    entry: &BootEntry,
) -> Option<&'static str> {
    match entry.action {
        EntryAction::BootToyOs => match boot_toy_os(canvas, config) {
            Ok(_) => None,
            Err(msg) => {
                show_error_screen(canvas, config, "Failed to boot Toy OS", msg);
                Some(msg)
            }
        },
        EntryAction::ChainloadEfi { path, detected } => {
            if !detected {
                return Some("Not installed on this EFI partition");
            }
            match chainload_efi(path) {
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

fn render_menu(
    canvas: &mut Canvas,
    config: &ToyBootConfig,
    entries: &[BootEntry],
    selected: usize,
    secs_left: Option<u32>,
    notice: Option<&str>,
) {
    canvas.clear(config.bg);

    let box_w = canvas.width.saturating_sub(120).min(780);
    let box_h = canvas.height.saturating_sub(110).min(520);
    let bx = (canvas.width.saturating_sub(box_w)) / 2;
    let by = (canvas.height.saturating_sub(box_h)) / 2;

    // Header title above box (classic GRUB feel)
    canvas.draw_text_centered(
        canvas.width / 2,
        by.saturating_sub(36),
        "ToyBoot v0.1  |  Toy OS Boot Manager",
        2,
        config.accent,
    );

    canvas.fill_rect(bx, by, box_w, box_h, config.panel_bg);
    if config.show_border {
        canvas.draw_rect(bx, by, box_w, box_h, 2, config.border);
    }

    let pad_x = 24;
    let row_x = bx + pad_x;
    let row_w = box_w.saturating_sub(pad_x * 2);
    let row_h = 54;
    let mut ry = by + 24;

    for (idx, entry) in entries.iter().enumerate() {
        let is_sel = idx == selected;
        let is_last = idx + 1 == entries.len();

        // Subtle separator before "Customize your bootloader"
        if is_last {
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
        let title_line = format!("{}{}", prefix, entry.title);
        canvas.draw_text(row_x + 14, ry + 8, &title_line, 2, title_color);
        canvas.draw_text(row_x + 46, ry + 32, entry.subtitle, 1, sub_color);

        ry += row_h + 8;
    }

    // Footer hints & countdown
    let footer_y = by + box_h + 16;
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

fn show_error_screen(canvas: &mut Canvas, config: &ToyBootConfig, title: &str, detail: &str) {
    canvas.clear(config.bg);
    canvas.draw_text(64, 80, title, 2, toyboot_common::Color::rgb(248, 81, 73));
    canvas.draw_text(64, 120, detail, 2, config.fg);
    canvas.draw_text(
        64,
        176,
        "Press any key to return to ToyBoot menu...",
        2,
        config.muted,
    );
    canvas.present();
    wait_any_key();
}
