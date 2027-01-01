use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use larpboot_common::{
    ASCII_BG_ESP_PATH, CONFIG_ESP_PATH, LarpBootConfig, MAX_CONFIG_SERIALIZE_LEN,
    WALLPAPER_ESP_PATH,
};
use uefi::boot;
use uefi::fs::{FileSystem, Path};

const CONFIG_DIR: &str = "\\EFI\\LarpBoot";

fn open_esp_fs() -> Option<FileSystem> {
    let sfs = boot::get_image_file_system(boot::image_handle()).ok()?;
    Some(FileSystem::new(sfs))
}

/// Loads `\EFI\LarpBoot\config.toml` from the EFI System Partition.
/// Falls back to `LarpBootConfig::default()` if the file is missing or unreadable.
pub fn load_config() -> LarpBootConfig {
    let Some(mut fs) = open_esp_fs() else {
        return LarpBootConfig::default();
    };
    let Ok(cstr) = uefi::CString16::try_from(CONFIG_ESP_PATH) else {
        return LarpBootConfig::default();
    };
    let Ok(bytes) = fs.read(Path::new(&cstr)) else {
        return LarpBootConfig::default();
    };
    match core::str::from_utf8(&bytes) {
        Ok(text) => LarpBootConfig::parse(text),
        Err(_) => LarpBootConfig::default(),
    }
}

/// Loads the configured wallpaper BMP from `\EFI\LarpBoot\<name>` (or `\EFI\LarpBoot\wallpaper.bmp`).
pub fn load_wallpaper_bytes(config: &LarpBootConfig) -> Option<Vec<u8>> {
    let name = config.wallpaper_str();
    if !name.is_empty() {
        let path = if name.starts_with('\\') {
            alloc::string::String::from(name)
        } else {
            format!("{}\\{}", CONFIG_DIR, name)
        };
        if let Ok(bytes) = read_esp_file(&path) {
            return Some(bytes);
        }
    }
    read_esp_file(WALLPAPER_ESP_PATH).ok()
}

/// Loads the configured ASCII background text from `\EFI\LarpBoot\<name>` (or `\EFI\LarpBoot\ascii.txt`).
/// Returns `None` when `ascii_bg` is empty (explicitly disabled).
pub fn load_ascii_bg(config: &LarpBootConfig) -> Option<String> {
    let name = config.ascii_bg_str();
    if name.is_empty() {
        return None;
    }
    let path = if name.starts_with('\\') {
        String::from(name)
    } else {
        format!("{}\\{}", CONFIG_DIR, name)
    };
    let bytes = read_esp_file(&path)
        .or_else(|_| read_esp_file(ASCII_BG_ESP_PATH))
        .ok()?;
    String::from_utf8(bytes).ok()
}

/// Lists available ASCII background files on the ESP (relative to `\EFI\LarpBoot\`),
/// starting with `""` (Off) so the live customizer can cycle presets cleanly.
pub fn list_ascii_presets() -> Vec<String> {
    let mut presets = alloc::vec![String::new()];
    let Some(mut fs) = open_esp_fs() else {
        return presets;
    };

    if let Ok(cstr) = uefi::CString16::try_from(ASCII_BG_ESP_PATH)
        && fs.try_exists(Path::new(&cstr)).unwrap_or(false)
    {
        presets.push(String::from("ascii.txt"));
    }

    let ascii_dir = format!("{}\\ascii", CONFIG_DIR);
    if let Ok(dir_cstr) = uefi::CString16::try_from(ascii_dir.as_str())
        && let Ok(iter) = fs.read_dir(Path::new(&dir_cstr))
    {
        for item in iter.flatten() {
            if item.is_directory() {
                continue;
            }
            let name = format!("{}", item.file_name());
            if name.to_ascii_lowercase().ends_with(".txt") {
                presets.push(format!("ascii\\{}", name));
            }
        }
    }
    presets
}

/// Saves `config` back to `\EFI\LarpBoot\config.toml` on the EFI System Partition.
pub fn save_config(config: &LarpBootConfig) -> Result<(), &'static str> {
    let mut fs = open_esp_fs().ok_or("ESP filesystem unavailable")?;
    let dir_cstr = uefi::CString16::try_from(CONFIG_DIR).map_err(|_| "Invalid config dir path")?;
    let file_cstr =
        uefi::CString16::try_from(CONFIG_ESP_PATH).map_err(|_| "Invalid config path")?;

    let _ = fs.create_dir_all(Path::new(&dir_cstr));

    let mut buf = [0u8; MAX_CONFIG_SERIALIZE_LEN];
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
