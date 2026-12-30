use alloc::vec::Vec;
use toyboot_common::ToyBootConfig;
use uefi::boot;
use uefi::fs::{FileSystem, Path};
use uefi::proto::media::fs::SimpleFileSystem;

const CONFIG_DIR: &str = "\\EFI\\ToyBoot";
const CONFIG_FILE: &str = "\\EFI\\ToyBoot\\config.toml";

fn open_esp_fs() -> Option<FileSystem> {
    let sfs = boot::get_image_file_system(boot::image_handle()).ok()?;
    Some(FileSystem::new(sfs))
}

/// Loads `\EFI\ToyBoot\config.toml` from the EFI System Partition.
/// Falls back to `ToyBootConfig::default()` if the file is missing or unreadable.
pub fn load_config() -> ToyBootConfig {
    let Some(mut fs) = open_esp_fs() else {
        return ToyBootConfig::default();
    };
    let Ok(bytes) = fs.read(Path::new(&uefi::CString16::try_from(CONFIG_FILE).unwrap())) else {
        return ToyBootConfig::default();
    };
    match core::str::from_utf8(&bytes) {
        Ok(text) => ToyBootConfig::parse(text),
        Err(_) => ToyBootConfig::default(),
    }
}

/// Saves `config` back to `\EFI\ToyBoot\config.toml` on the EFI System Partition.
pub fn save_config(config: &ToyBootConfig) -> Result<(), &'static str> {
    let mut fs = open_esp_fs().ok_or("ESP filesystem unavailable")?;
    let dir_cstr = uefi::CString16::try_from(CONFIG_DIR).map_err(|_| "Invalid config dir path")?;
    let file_cstr = uefi::CString16::try_from(CONFIG_FILE).map_err(|_| "Invalid config path")?;

    let _ = fs.create_dir_all(Path::new(&dir_cstr));

    let mut buf = [0u8; 2048];
    let len = config.serialize(&mut buf);
    fs.write(Path::new(&file_cstr), &buf[..len])
        .map_err(|_| "Failed to write config.toml")
}

/// Reads an arbitrary file from the boot ESP into a `Vec<u8>`.
pub fn read_esp_file(path: &str) -> Result<Vec<u8>, &'static str> {
    let mut fs = open_esp_fs().ok_or("ESP filesystem unavailable")?;
    let cstr = uefi::CString16::try_from(path).map_err(|_| "Invalid path")?;
    fs.read(Path::new(&cstr))
        .map_err(|_| "File not found on ESP")
}

/// Checks whether a file exists on the boot ESP (or any mounted SimpleFileSystem handle).
pub fn esp_file_exists(path: &str) -> bool {
    let Ok(cstr) = uefi::CString16::try_from(path) else {
        return false;
    };
    let Ok(handles) = boot::find_handles::<SimpleFileSystem>() else {
        return false;
    };
    for handle in handles {
        if let Ok(sfs) = boot::open_protocol_exclusive::<SimpleFileSystem>(handle) {
            let mut fs = FileSystem::new(sfs);
            if fs.try_exists(Path::new(&cstr)).unwrap_or(false) {
                return true;
            }
        }
    }
    false
}
