use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use larpboot_common::LarpBootConfig;
use uefi::boot::{self, LoadImageSource};
use uefi::fs::{FileSystem, Path};
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::runtime::{self, ResetType, VariableAttributes, VariableVendor};
use uefi::{CStr16, CString16, Handle, Status, cstr16};

use crate::gfx::EntryIcon;

const MAX_DISCOVERED_ENTRIES: usize = 12;

#[derive(Clone, Debug)]
pub enum EntryAction {
    BootLarpOs,
    ChainloadEfi {
        path: String,
        fs_handle: Option<Handle>,
    },
    MemoryTest,
    UefiSettings,
    Customize,
}

#[derive(Clone, Debug)]
pub struct BootEntry {
    pub title: String,
    pub subtitle: String,
    pub action: EntryAction,
}

impl BootEntry {
    pub fn icon(&self) -> EntryIcon {
        match self.action {
            EntryAction::BootLarpOs => EntryIcon::LarpBoot,
            EntryAction::MemoryTest => EntryIcon::Memory,
            EntryAction::UefiSettings => EntryIcon::Firmware,
            EntryAction::Customize => EntryIcon::Customize,
            EntryAction::ChainloadEfi { .. } => {
                let lower = self.title.to_ascii_lowercase();
                if lower.contains("windows") {
                    EntryIcon::Windows
                } else {
                    EntryIcon::Linux
                }
            }
        }
    }
}

/// Discovers custom `[[entry]]` entries and auto-scans `\EFI\<vendor>` across all
/// mounted ESP filesystems in a single pass, caching the owning `Handle` for O(1) chainload.
pub fn discover_entries(config: &LarpBootConfig) -> Vec<BootEntry> {
    let custom_cfg = config.custom_entries_slice();
    let mut custom_handles: Vec<Option<Handle>> = alloc::vec![None; custom_cfg.len()];
    let mut seen_paths: Vec<String> = Vec::with_capacity(custom_cfg.len() + 8);
    for c in custom_cfg {
        seen_paths.push(c.path_str().to_ascii_lowercase());
    }

    let mut discovered: Vec<BootEntry> = Vec::new();

    if let Ok(handles) = boot::find_handles::<SimpleFileSystem>() {
        for handle in handles {
            let Ok(sfs) = boot::open_protocol_exclusive::<SimpleFileSystem>(handle) else {
                continue;
            };
            let mut fs = FileSystem::new(sfs);

            // Resolve handles for user-defined [[entry]] paths in the same pass.
            for (idx, custom) in custom_cfg.iter().enumerate() {
                if custom_handles[idx].is_none()
                    && let Ok(cstr) = CString16::try_from(custom.path_str())
                    && fs.try_exists(Path::new(&cstr)).unwrap_or(false)
                {
                    custom_handles[idx] = Some(handle);
                }
            }

            if discovered.len() < MAX_DISCOVERED_ENTRIES {
                scan_esp_efi_dir(&mut fs, handle, &mut seen_paths, &mut discovered);
            }
        }
    }

    let mut entries = Vec::with_capacity(custom_cfg.len() + discovered.len() + 4);

    for (idx, custom) in custom_cfg.iter().enumerate() {
        let path = String::from(custom.path_str());
        let subtitle = if custom_handles[idx].is_some() {
            format!("Custom entry ({})", path)
        } else {
            format!("Not found on ESP ({})", path)
        };
        entries.push(BootEntry {
            title: String::from(custom.title_str()),
            subtitle,
            action: EntryAction::ChainloadEfi {
                path,
                fs_handle: custom_handles[idx],
            },
        });
    }

    entries.push(BootEntry {
        title: String::from("larpOS"),
        subtitle: String::from("Boot \\EFI\\LarpBoot\\kernel.elf"),
        action: EntryAction::BootLarpOs,
    });

    entries.extend(discovered);

    entries.push(BootEntry {
        title: String::from("Memory Test (RAM Diagnostic)"),
        subtitle: String::from("Inspect UEFI memory map & run 4 MiB pattern check"),
        action: EntryAction::MemoryTest,
    });
    entries.push(BootEntry {
        title: String::from("UEFI Firmware Settings"),
        subtitle: String::from("Reboot directly into system BIOS / UEFI setup"),
        action: EntryAction::UefiSettings,
    });
    entries.push(BootEntry {
        title: String::from("Customize your bootloader"),
        subtitle: String::from("Themes, colors, ASCII art & boot Easter eggs"),
        action: EntryAction::Customize,
    });

    entries
}

/// Resolves the initial selected entry index from `config.default_entry`.
/// Prefers exact case-insensitive match, then prefix match, else `0`.
pub fn resolve_default_entry(entries: &[BootEntry], default_name: &str) -> usize {
    let target = default_name.trim();
    if target.is_empty() || entries.is_empty() {
        return 0;
    }
    if let Some(idx) = entries
        .iter()
        .position(|e| e.title.eq_ignore_ascii_case(target))
    {
        return idx;
    }
    let target_lower = target.to_ascii_lowercase();
    entries
        .iter()
        .position(|e| e.title.to_ascii_lowercase().starts_with(&target_lower))
        .unwrap_or(0)
}

fn scan_esp_efi_dir(
    fs: &mut FileSystem,
    handle: Handle,
    seen_paths: &mut Vec<String>,
    out: &mut Vec<BootEntry>,
) {
    let Ok(dir_iter) = fs.read_dir(Path::new(cstr16!("\\EFI"))) else {
        return;
    };

    let mut vendors: Vec<String> = Vec::new();
    for item in dir_iter.flatten() {
        if !item.is_directory() {
            continue;
        }
        let name = format!("{}", item.file_name());
        if name == "." || name == ".." {
            continue;
        }
        let lower = name.to_ascii_lowercase();
        // Skip LarpBoot itself and UEFI removable fallback dir to prevent self-chainload loops.
        if lower == "larpboot" || lower == "boot" {
            continue;
        }
        vendors.push(name);
    }

    for vendor in vendors {
        if out.len() >= MAX_DISCOVERED_ENTRIES {
            break;
        }
        let vendor_dir = format!("\\EFI\\{}", vendor);
        let mut best = pick_best_efi_in_dir(fs, &vendor_dir);

        // Windows and some OEMs place their loader inside `\EFI\<vendor>\Boot\`.
        let boot_subdir = format!("{}\\Boot", vendor_dir);
        if let Some(sub_best) = pick_best_efi_in_dir(fs, &boot_subdir)
            && best.as_ref().is_none_or(|b| sub_best.0 < b.0)
        {
            best = Some(sub_best);
        }

        if let Some((_, rel_path, file_name)) = best {
            let norm = rel_path.to_ascii_lowercase();
            if seen_paths.iter().any(|p| p == &norm) {
                continue;
            }
            seen_paths.push(norm);
            let title = friendly_vendor_title(&vendor, &file_name);
            let subtitle = format!("Detected {}", rel_path);
            out.push(BootEntry {
                title,
                subtitle,
                action: EntryAction::ChainloadEfi {
                    path: rel_path,
                    fs_handle: Some(handle),
                },
            });
        }
    }
}

/// Scans a single directory for bootable `.efi` binaries and returns `(priority, full_path, filename)`
/// for the highest-priority primary loader, ignoring helper binaries like `mmx64.efi` / `fbx64.efi`.
fn pick_best_efi_in_dir(fs: &mut FileSystem, dir_path: &str) -> Option<(u8, String, String)> {
    let cstr = CString16::try_from(dir_path).ok()?;
    let iter = fs.read_dir(Path::new(&cstr)).ok()?;

    let mut best: Option<(u8, String, String)> = None;
    for item in iter.flatten() {
        if item.is_directory() {
            continue;
        }
        let file = format!("{}", item.file_name());
        let lower = file.to_ascii_lowercase();
        if !lower.ends_with(".efi") || is_helper_efi(&lower) {
            continue;
        }
        let prio = efi_priority(&lower);
        if best.as_ref().is_none_or(|b| prio < b.0) {
            let full = format!("{}\\{}", dir_path, file);
            best = Some((prio, full, file));
        }
    }
    best
}

fn is_helper_efi(lower_name: &str) -> bool {
    matches!(
        lower_name,
        "mmx64.efi"
            | "fbx64.efi"
            | "mokmanager.efi"
            | "bootmgr.efi"
            | "memtest86.efi"
            | "memtestx64.efi"
    ) || lower_name.starts_with("fwup")
}

fn efi_priority(lower_name: &str) -> u8 {
    match lower_name {
        "bootmgfw.efi" => 0,
        "grubx64.efi" => 1,
        "systemd-bootx64.efi" => 2,
        "shimx64.efi" => 3,
        "refind_x64.efi" => 4,
        "limine.efi" | "bootx64.efi" => 5,
        name if name.starts_with("vmlinuz") => 6,
        _ => 10,
    }
}

fn friendly_vendor_title(vendor: &str, file_name: &str) -> String {
    let v = vendor.to_ascii_lowercase();
    let f = file_name.to_ascii_lowercase();
    if v == "microsoft" || f == "bootmgfw.efi" {
        return String::from("Windows Boot Manager");
    }
    let known = match v.as_str() {
        "arch" | "archlinux" => Some("Arch Linux"),
        "ubuntu" => Some("Ubuntu"),
        "fedora" => Some("Fedora"),
        "debian" => Some("Debian"),
        "nixos" => Some("NixOS"),
        "opensuse" | "suse" => Some("openSUSE"),
        "manjaro" => Some("Manjaro"),
        "endeavouros" => Some("EndeavourOS"),
        "cachyos" => Some("CachyOS"),
        "pop" | "pop_os" => Some("Pop!_OS"),
        "gentoo" => Some("Gentoo"),
        "void" | "void_grub" => Some("Void Linux"),
        "systemd" => Some("Linux (systemd-boot)"),
        "refind" => Some("rEFInd"),
        "limine" => Some("Limine"),
        "linux" => Some("Linux"),
        _ => None,
    };
    if let Some(label) = known {
        return String::from(label);
    }
    // Capitalize first ASCII character of unknown vendor folder name.
    let mut out = String::with_capacity(vendor.len());
    let mut chars = vendor.chars();
    if let Some(first) = chars.next() {
        out.push(first.to_ascii_uppercase());
        out.push_str(chars.as_str());
    }
    out
}

/// Chainloads another `.efi` image. Uses the cached ESP `Handle` when known for O(1) loading,
/// falling back to scanning mounted ESPs if `fs_handle` is `None`.
pub fn chainload_efi(path: &str, fs_handle: Option<Handle>) -> Result<(), &'static str> {
    let cstr = CString16::try_from(path).map_err(|_| "Invalid EFI path")?;

    if let Some(handle) = fs_handle
        && let Ok(bytes) = read_efi_from_handle(handle, &cstr)
    {
        return load_and_start_efi(&bytes);
    }

    let handles = boot::find_handles::<SimpleFileSystem>().map_err(|_| "No ESP found")?;
    for handle in handles {
        if let Ok(bytes) = read_efi_from_handle(handle, &cstr) {
            return load_and_start_efi(&bytes);
        }
    }

    Err("Target .efi binary was not found on any ESP")
}

fn read_efi_from_handle(handle: Handle, cstr: &CString16) -> Result<Vec<u8>, ()> {
    let sfs = boot::open_protocol_exclusive::<SimpleFileSystem>(handle).map_err(|_| ())?;
    let mut fs = FileSystem::new(sfs);
    fs.read(Path::new(cstr)).map_err(|_| ())
}

fn load_and_start_efi(bytes: &[u8]) -> Result<(), &'static str> {
    let image = boot::load_image(
        boot::image_handle(),
        LoadImageSource::FromBuffer {
            buffer: bytes,
            file_path: None,
        },
    )
    .map_err(|_| "UEFI LoadImage failed")?;

    boot::start_image(image).map_err(|_| "UEFI StartImage failed")?;
    Ok(())
}

/// Sets `OsIndications` to `EFI_OS_INDICATIONS_BOOT_TO_FW_UI` (bit 0) and performs a cold reset.
pub fn reboot_to_uefi_settings() -> Result<(), &'static str> {
    const EFI_OS_INDICATIONS_BOOT_TO_FW_UI: u64 = 0x0000_0000_0000_0001;
    let var_name: &CStr16 = cstr16!("OsIndications");
    let data = EFI_OS_INDICATIONS_BOOT_TO_FW_UI.to_le_bytes();
    let attrs = VariableAttributes::NON_VOLATILE
        | VariableAttributes::BOOTSERVICE_ACCESS
        | VariableAttributes::RUNTIME_ACCESS;

    runtime::set_variable(var_name, &VariableVendor::GLOBAL_VARIABLE, attrs, &data)
        .map_err(|_| "Firmware does not support OsIndications reboot")?;

    runtime::reset(ResetType::COLD, Status::SUCCESS, None);
}
