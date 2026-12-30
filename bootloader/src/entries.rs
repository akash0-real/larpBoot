use alloc::vec::Vec;
use uefi::boot::{self, LoadImageSource};
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::runtime::{self, ResetType, VariableAttributes, VariableVendor};
use uefi::{CStr16, CString16, Status, cstr16};

const LINUX_CANDIDATES: &[&str] = &[
    "\\EFI\\arch\\grubx64.efi",
    "\\EFI\\ubuntu\\grubx64.efi",
    "\\EFI\\fedora\\grubx64.efi",
    "\\EFI\\debian\\grubx64.efi",
    "\\EFI\\systemd\\systemd-bootx64.efi",
    "\\EFI\\linux\\vmlinuz.efi",
];

const WINDOWS_EFI: &str = "\\EFI\\Microsoft\\Boot\\bootmgfw.efi";

#[derive(Clone, Debug)]
pub enum EntryAction {
    BootLarpOs,
    ChainloadEfi { path: &'static str, detected: bool },
    MemoryTest,
    UefiSettings,
    Customize,
}

#[derive(Clone, Debug)]
pub struct BootEntry {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub action: EntryAction,
}

/// Builds the familiar GRUB-style boot menu in a single pass over mounted ESP filesystems.
pub fn discover_entries() -> Vec<BootEntry> {
    let mut linux_path: Option<&'static str> = None;
    let mut windows_found = false;

    if let Ok(handles) = boot::find_handles::<SimpleFileSystem>() {
        for handle in handles {
            if let Ok(sfs) = boot::open_protocol_exclusive::<SimpleFileSystem>(handle) {
                let mut fs = uefi::fs::FileSystem::new(sfs);
                if linux_path.is_none() {
                    for &candidate in LINUX_CANDIDATES {
                        if let Ok(cstr) = CString16::try_from(candidate)
                            && fs.try_exists(uefi::fs::Path::new(&cstr)).unwrap_or(false)
                        {
                            linux_path = Some(candidate);
                            break;
                        }
                    }
                }
                if !windows_found
                    && let Ok(cstr) = CString16::try_from(WINDOWS_EFI)
                    && fs.try_exists(uefi::fs::Path::new(&cstr)).unwrap_or(false)
                {
                    windows_found = true;
                }
                if linux_path.is_some() && windows_found {
                    break;
                }
            }
        }
    }

    alloc::vec![
        BootEntry {
            title: "larpOS",
            subtitle: "Boot \\EFI\\LarpBoot\\kernel.elf",
            action: EntryAction::BootLarpOs,
        },
        BootEntry {
            title: "Linux",
            subtitle: if linux_path.is_some() {
                "Detected EFI bootloader on ESP"
            } else {
                "Not detected on this ESP"
            },
            action: EntryAction::ChainloadEfi {
                path: linux_path.unwrap_or(LINUX_CANDIDATES[0]),
                detected: linux_path.is_some(),
            },
        },
        BootEntry {
            title: "Windows Boot Manager",
            subtitle: if windows_found {
                "Detected \\EFI\\Microsoft\\Boot\\bootmgfw.efi"
            } else {
                "Not detected on this ESP"
            },
            action: EntryAction::ChainloadEfi {
                path: WINDOWS_EFI,
                detected: windows_found,
            },
        },
        BootEntry {
            title: "Memory Test (RAM Diagnostic)",
            subtitle: "Inspect UEFI memory map & run 4 MiB pattern check",
            action: EntryAction::MemoryTest,
        },
        BootEntry {
            title: "UEFI Firmware Settings",
            subtitle: "Reboot directly into system BIOS / UEFI setup",
            action: EntryAction::UefiSettings,
        },
        BootEntry {
            title: "Customize your bootloader",
            subtitle: "Themes, colors, button interaction & boot Easter eggs",
            action: EntryAction::Customize,
        },
    ]
}

/// Chainloads another `.efi` image from any mounted FAT32 EFI System Partition.
pub fn chainload_efi(path: &str) -> Result<(), &'static str> {
    let cstr = CString16::try_from(path).map_err(|_| "Invalid EFI path")?;
    let handles = boot::find_handles::<SimpleFileSystem>().map_err(|_| "No ESP found")?;

    for handle in handles {
        if let Ok(sfs) = boot::open_protocol_exclusive::<SimpleFileSystem>(handle) {
            let mut fs = uefi::fs::FileSystem::new(sfs);
            if let Ok(bytes) = fs.read(uefi::fs::Path::new(&cstr)) {
                let image = boot::load_image(
                    boot::image_handle(),
                    LoadImageSource::FromBuffer {
                        buffer: &bytes,
                        file_path: None,
                    },
                )
                .map_err(|_| "UEFI LoadImage failed")?;

                boot::start_image(image).map_err(|_| "UEFI StartImage failed")?;
                return Ok(());
            }
        }
    }

    Err("Target .efi binary was not found on any ESP")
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
