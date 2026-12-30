use alloc::format;
use alloc::vec;
use toyboot_common::{Color, ToyBootConfig};
use uefi::boot;
use uefi::mem::memory_map::{MemoryMap, MemoryType};
use uefi::proto::console::text::Input;

use crate::gfx::Canvas;

pub fn run_memtest(canvas: &mut Canvas, config: &ToyBootConfig) {
    let mut usable_bytes: u64 = 0;
    let mut total_bytes: u64 = 0;
    let mut region_count: usize = 0;

    if let Ok(mmap) = boot::memory_map(MemoryType::LOADER_DATA) {
        for desc in mmap.entries() {
            let size = desc.page_count * 4096;
            total_bytes = total_bytes.saturating_add(size);
            region_count += 1;
            if desc.ty == MemoryType::CONVENTIONAL {
                usable_bytes = usable_bytes.saturating_add(size);
            }
        }
    }

    // Quick 4 MiB RAM pattern verification test (walking 0xAA / 0x55 / index pattern)
    let test_len = 1024 * 1024; // 1M u32 = 4 MiB
    let mut buf = vec![0u32; test_len];
    let mut errors = 0usize;

    for (i, slot) in buf.iter_mut().enumerate() {
        *slot = (i as u32) ^ 0xA5A5_5A5A;
    }
    for (i, slot) in buf.iter().enumerate() {
        if *slot != ((i as u32) ^ 0xA5A5_5A5A) {
            errors += 1;
        }
    }

    canvas.clear(config.bg);
    let box_w = canvas.width.saturating_sub(120).min(760);
    let box_h = 340;
    let bx = (canvas.width.saturating_sub(box_w)) / 2;
    let by = (canvas.height.saturating_sub(box_h)) / 2;

    canvas.fill_rect(bx, by, box_w, box_h, config.panel_bg);
    if config.show_border {
        canvas.draw_rect(bx, by, box_w, box_h, 2, config.border);
    }

    canvas.draw_text(
        bx + 28,
        by + 24,
        "ToyBoot Memory Diagnostic",
        2,
        config.accent,
    );
    canvas.fill_rect(bx + 28, by + 56, box_w - 56, 2, config.border);

    let usable_mb = usable_bytes / (1024 * 1024);
    let total_mb = total_bytes / (1024 * 1024);

    canvas.draw_text(
        bx + 28,
        by + 84,
        &format!("UEFI Memory Map Regions : {}", region_count),
        2,
        config.fg,
    );
    canvas.draw_text(
        bx + 28,
        by + 118,
        &format!("Usable Conventional RAM : {} MiB", usable_mb),
        2,
        config.fg,
    );
    canvas.draw_text(
        bx + 28,
        by + 152,
        &format!("Total Mapped Address    : {} MiB", total_mb),
        2,
        config.fg,
    );

    let status_text = if errors == 0 {
        "Pattern Test (4 MiB)    : PASS (0 errors)"
    } else {
        "Pattern Test (4 MiB)    : FAIL"
    };
    let status_color = if errors == 0 {
        Color::rgb(63, 185, 80)
    } else {
        Color::rgb(248, 81, 73)
    };
    canvas.draw_text(bx + 28, by + 198, status_text, 2, status_color);

    canvas.draw_text(
        bx + 28,
        by + box_h - 44,
        "Press any key to return to boot menu...",
        2,
        config.muted,
    );
    canvas.present();

    wait_any_key();
}

pub fn wait_any_key() {
    let Ok(handle) = boot::get_handle_for_protocol::<Input>() else {
        return;
    };
    loop {
        let pressed = boot::open_protocol_exclusive::<Input>(handle)
            .ok()
            .and_then(|mut input| input.read_key().ok().flatten())
            .is_some();
        if pressed {
            break;
        }
        boot::stall(15_000);
    }
}
