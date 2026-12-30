use alloc::vec::Vec;
use core::arch::x86_64::_rdtsc;
use toyboot_common::{BootInfo, Color, MemoryKind, MemoryRegion, TOYBOOT_MAGIC, ToyBootConfig};
use uefi::boot::{self, AllocateType, MemoryType};
use uefi::mem::memory_map::MemoryMap;

use crate::config_io::read_esp_file;
use crate::gfx::Canvas;

const KERNEL_ESP_PATH: &str = "\\EFI\\ToyBoot\\kernel.elf";
const MAX_MEM_REGIONS: usize = 256;

#[repr(C)]
#[derive(Clone, Copy)]
struct Elf64Header {
    e_ident: [u8; 16],
    e_type: u16,
    e_machine: u16,
    e_version: u32,
    e_entry: u64,
    e_phoff: u64,
    e_shoff: u64,
    e_flags: u32,
    e_ehsize: u16,
    e_phentsize: u16,
    e_phnum: u16,
    e_shentsize: u16,
    e_shnum: u16,
    e_shstrndx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Elf64ProgramHeader {
    p_type: u32,
    p_flags: u32,
    p_offset: u64,
    p_vaddr: u64,
    p_paddr: u64,
    p_filesz: u64,
    p_memsz: u64,
    p_align: u64,
}

const PT_LOAD: u32 = 1;

/// Loads `\EFI\ToyBoot\kernel.elf`, displays real boot logs + Easter egg,
/// exits UEFI boot services, and jumps to `kernel_main(&BootInfo)`.
pub fn boot_toy_os(canvas: &mut Canvas, config: &ToyBootConfig) -> Result<!, &'static str> {
    let seed = unsafe { _rdtsc() };
    let easter_egg = config.pick_easter_egg(seed);

    let mut log_y = 64usize;
    canvas.clear(config.bg);
    canvas.draw_text(48, 24, "ToyBoot -> Toy OS", 2, config.accent);
    canvas.fill_rect(48, 52, canvas.width.saturating_sub(96), 2, config.border);
    canvas.present();

    let ok_color = Color::rgb(63, 185, 80);

    push_log(
        canvas,
        config,
        &mut log_y,
        "[OK]",
        "Mounted EFI System Partition",
        ok_color,
    );
    let elf_bytes = read_esp_file(KERNEL_ESP_PATH)?;
    push_log(
        canvas,
        config,
        &mut log_y,
        "[OK]",
        "Loaded \\EFI\\ToyBoot\\kernel.elf",
        ok_color,
    );

    if let Some(egg) = easter_egg {
        canvas.draw_text(48, log_y + 6, ">>", 2, config.accent);
        canvas.draw_text(48 + 44, log_y + 6, egg, 2, config.accent);
        log_y += 34;
        canvas.present();
    }

    let entry_addr = load_elf_segments(&elf_bytes)?;
    push_log(
        canvas,
        config,
        &mut log_y,
        "[OK]",
        "Mapped ELF64 kernel segments",
        ok_color,
    );

    // Allocate persistent pages (LOADER_DATA) for BootInfo + MemoryRegion table
    // so they remain valid after exit_boot_services().
    let boot_info_ptr = boot::allocate_pages(AllocateType::AnyPages, MemoryType::LOADER_DATA, 2)
        .map_err(|_| "Failed to allocate BootInfo pages")?
        .as_ptr() as *mut BootInfo;

    let regions_ptr = unsafe { (boot_info_ptr as *mut u8).add(4096) as *mut MemoryRegion };

    let mut boot_info = BootInfo {
        magic: TOYBOOT_MAGIC,
        framebuffer: canvas.framebuffer_info(),
        memory_regions_ptr: regions_ptr as u64,
        memory_region_count: 0,
        total_usable_bytes: 0,
        theme_bg: config.bg,
        theme_fg: config.fg,
        theme_accent: config.accent,
        boot_message: [0; 96],
        boot_message_len: 0,
    };

    if let Some(egg) = easter_egg {
        boot_info.set_boot_message(egg);
    }

    push_log(
        canvas,
        config,
        &mut log_y,
        "[OK]",
        "Exiting UEFI boot services & jumping to kernel...",
        ok_color,
    );

    // Brief beat so the user can actually read the Easter egg before the kernel takes over
    let delay_us = match config.animation_speed {
        1 => 900_000,
        2 => 650_000,
        3 => 450_000,
        4 => 250_000,
        _ => 120_000,
    };
    boot::stall(delay_us);

    // Exit UEFI Boot Services and snapshot final memory map
    let mmap = unsafe { boot::exit_boot_services(Some(MemoryType::LOADER_DATA)) };

    let mut count = 0usize;
    let mut usable = 0u64;
    for desc in mmap.entries() {
        let len = desc.page_count * 4096;
        let kind = match desc.ty {
            MemoryType::CONVENTIONAL => {
                usable = usable.saturating_add(len);
                MemoryKind::Usable
            }
            MemoryType::ACPI_RECLAIM => MemoryKind::AcpiReclaimable,
            MemoryType::BOOT_SERVICES_CODE
            | MemoryType::BOOT_SERVICES_DATA
            | MemoryType::LOADER_CODE => MemoryKind::BootloaderReclaimable,
            MemoryType::LOADER_DATA => MemoryKind::KernelAndModules,
            _ => MemoryKind::Reserved,
        };
        if count < MAX_MEM_REGIONS {
            unsafe {
                regions_ptr.add(count).write(MemoryRegion {
                    start: desc.phys_start,
                    len,
                    kind,
                });
            }
            count += 1;
        }
    }

    boot_info.memory_region_count = count;
    boot_info.total_usable_bytes = usable;
    unsafe {
        boot_info_ptr.write(boot_info);
    }

    let kernel_entry: extern "sysv64" fn(&'static BootInfo) -> ! =
        unsafe { core::mem::transmute(entry_addr as usize) };

    kernel_entry(unsafe { &*boot_info_ptr })
}

fn push_log(
    canvas: &mut Canvas,
    config: &ToyBootConfig,
    log_y: &mut usize,
    tag: &str,
    msg: &str,
    tag_color: Color,
) {
    if config.show_kernel_logs {
        canvas.draw_text(48, *log_y, tag, 2, tag_color);
        canvas.draw_text(48 + tag.len() * 16 + 12, *log_y, msg, 2, config.fg);
        *log_y += 26;
        canvas.present();
    }
}

fn load_elf_segments(bytes: &[u8]) -> Result<u64, &'static str> {
    if bytes.len() < core::mem::size_of::<Elf64Header>() {
        return Err("Kernel ELF is truncated");
    }

    let header: Elf64Header =
        unsafe { core::ptr::read_unaligned(bytes.as_ptr() as *const Elf64Header) };

    if &header.e_ident[0..4] != b"\x7fELF" || header.e_ident[4] != 2 {
        return Err("Kernel is not a valid 64-bit ELF");
    }

    let phoff = header.e_phoff as usize;
    let phentsize = header.e_phentsize as usize;
    let phnum = header.e_phnum as usize;

    let mut load_segments: Vec<Elf64ProgramHeader> = Vec::new();
    for i in 0..phnum {
        let off = phoff + i * phentsize;
        if off + core::mem::size_of::<Elf64ProgramHeader>() > bytes.len() {
            return Err("Invalid ELF program header table");
        }
        let ph: Elf64ProgramHeader = unsafe {
            core::ptr::read_unaligned(bytes.as_ptr().add(off) as *const Elf64ProgramHeader)
        };
        if ph.p_type == PT_LOAD && ph.p_memsz > 0 {
            load_segments.push(ph);
        }
    }

    if load_segments.is_empty() {
        return Err("Kernel ELF has no PT_LOAD segments");
    }

    for ph in load_segments {
        let dst_addr = if ph.p_paddr != 0 {
            ph.p_paddr
        } else {
            ph.p_vaddr
        };
        let page_start = dst_addr & !0xFFF;
        let page_offset = (dst_addr - page_start) as usize;
        let total_span = page_offset + ph.p_memsz as usize;
        let page_count = total_span.div_ceil(4096);

        // Attempt exact physical allocation; if already allocated by an adjacent segment, continue.
        let _ = boot::allocate_pages(
            AllocateType::Address(page_start),
            MemoryType::LOADER_DATA,
            page_count,
        );

        let file_start = ph.p_offset as usize;
        let file_len = ph.p_filesz as usize;
        if file_start + file_len > bytes.len() {
            return Err("ELF segment exceeds file bounds");
        }

        unsafe {
            let dst = dst_addr as *mut u8;
            core::ptr::copy_nonoverlapping(bytes.as_ptr().add(file_start), dst, file_len);
            let bss_len = (ph.p_memsz as usize).saturating_sub(file_len);
            if bss_len > 0 {
                core::ptr::write_bytes(dst.add(file_len), 0, bss_len);
            }
        }
    }

    Ok(header.e_entry)
}
