use std::fs::{self, OpenOptions};
use std::io::{Cursor, Seek, SeekFrom, Write};
use std::path::PathBuf;

use fatfs::{FatType, FileSystem, FormatVolumeOptions, FsOptions};
use larpboot_common::{LarpBootConfig, MAX_CONFIG_SERIALIZE_LEN};

const SECTOR_SIZE: u64 = 512;
const PART_START_LBA: u32 = 2048; // 1 MiB alignment
const PART_SECTORS: u32 = 129_024; // ~63 MiB FAT32 EFI System Partition
const IMAGE_SIZE_BYTES: u64 = (PART_START_LBA as u64 + PART_SECTORS as u64) * SECTOR_SIZE;

fn main() {
    let mut bootloader_path: Option<PathBuf> = None;
    let mut kernel_path: Option<PathBuf> = None;
    let mut output_path: Option<PathBuf> = None;
    let mut config_path: Option<PathBuf> = None;
    let mut wallpaper_path: Option<PathBuf> = None;
    let mut ascii_path: Option<PathBuf> = None;
    let mut ascii_dir_path: Option<PathBuf> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--bootloader" => bootloader_path = args.next().map(PathBuf::from),
            "--kernel" => kernel_path = args.next().map(PathBuf::from),
            "--output" => output_path = args.next().map(PathBuf::from),
            "--config" => config_path = args.next().map(PathBuf::from),
            "--wallpaper" => wallpaper_path = args.next().map(PathBuf::from),
            "--ascii" => ascii_path = args.next().map(PathBuf::from),
            "--ascii-dir" => ascii_dir_path = args.next().map(PathBuf::from),
            other => {
                eprintln!("Unknown argument: {other}");
                print_usage();
                std::process::exit(1);
            }
        }
    }

    let bootloader = bootloader_path.unwrap_or_else(|| {
        print_usage();
        std::process::exit(1);
    });
    let kernel = kernel_path.unwrap_or_else(|| {
        print_usage();
        std::process::exit(1);
    });
    let output = output_path.unwrap_or_else(|| PathBuf::from("target/larpos-uefi.img"));

    let bootloader_bytes = fs::read(&bootloader)
        .unwrap_or_else(|e| panic!("failed to read bootloader {}: {e}", bootloader.display()));
    let kernel_bytes = fs::read(&kernel)
        .unwrap_or_else(|e| panic!("failed to read kernel {}: {e}", kernel.display()));

    let config_bytes = if let Some(cfg_p) = &config_path {
        fs::read(cfg_p).unwrap_or_else(|e| panic!("failed to read config {}: {e}", cfg_p.display()))
    } else {
        let mut buf = [0u8; MAX_CONFIG_SERIALIZE_LEN];
        let len = LarpBootConfig::default().serialize(&mut buf);
        buf[..len].to_vec()
    };

    let wallpaper_bytes = wallpaper_path.as_ref().map(|wp| {
        fs::read(wp).unwrap_or_else(|e| panic!("failed to read wallpaper {}: {e}", wp.display()))
    });

    let ascii_bytes = ascii_path.as_ref().map(|ap| {
        fs::read(ap).unwrap_or_else(|e| panic!("failed to read ascii art {}: {e}", ap.display()))
    });

    let mut ascii_presets: Vec<(String, Vec<u8>)> = Vec::new();
    if let Some(dir) = &ascii_dir_path
        && let Ok(entries) = fs::read_dir(dir)
    {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("txt"))
                && let Some(name) = p.file_name().and_then(|n| n.to_str())
                && let Ok(bytes) = fs::read(&p)
            {
                ascii_presets.push((name.to_string(), bytes));
            }
        }
    }

    let part_size = (PART_SECTORS as usize) * (SECTOR_SIZE as usize);
    let mut part_buf = vec![0u8; part_size];
    {
        let mut cursor = Cursor::new(&mut part_buf[..]);
        let format_opts = FormatVolumeOptions::new()
            .fat_type(FatType::Fat32)
            .volume_label(*b"LARPOS_ESP ");
        fatfs::format_volume(&mut cursor, format_opts).expect("failed to format FAT32 partition");

        cursor.seek(SeekFrom::Start(0)).expect("seek failed");
        let fs = FileSystem::new(cursor, FsOptions::new()).expect("failed to mount FAT32");
        let root = fs.root_dir();

        let efi_dir = root.create_dir("EFI").expect("create /EFI");
        let boot_dir = efi_dir.create_dir("BOOT").expect("create /EFI/BOOT");
        let larpboot_dir = efi_dir
            .create_dir("LarpBoot")
            .expect("create /EFI/LarpBoot");

        let mut bootx64 = boot_dir
            .create_file("BOOTX64.EFI")
            .expect("create BOOTX64.EFI");
        bootx64
            .write_all(&bootloader_bytes)
            .expect("write BOOTX64.EFI");
        bootx64.flush().expect("flush BOOTX64.EFI");

        let mut kernel_file = larpboot_dir
            .create_file("kernel.elf")
            .expect("create kernel.elf");
        kernel_file
            .write_all(&kernel_bytes)
            .expect("write kernel.elf");
        kernel_file.flush().expect("flush kernel.elf");

        let mut cfg_file = larpboot_dir
            .create_file("config.toml")
            .expect("create config.toml");
        cfg_file
            .write_all(&config_bytes)
            .expect("write config.toml");
        cfg_file.flush().expect("flush config.toml");

        if let Some(wp_bytes) = wallpaper_bytes {
            let mut wp_file = larpboot_dir
                .create_file("wallpaper.bmp")
                .expect("create wallpaper.bmp");
            wp_file.write_all(&wp_bytes).expect("write wallpaper.bmp");
            wp_file.flush().expect("flush wallpaper.bmp");
        }

        if let Some(art_bytes) = ascii_bytes {
            let mut art_file = larpboot_dir
                .create_file("ascii.txt")
                .expect("create ascii.txt");
            art_file.write_all(&art_bytes).expect("write ascii.txt");
            art_file.flush().expect("flush ascii.txt");
        }

        if !ascii_presets.is_empty() {
            let ascii_sub = larpboot_dir
                .create_dir("ascii")
                .expect("create /EFI/LarpBoot/ascii");
            for (name, bytes) in &ascii_presets {
                let mut f = ascii_sub
                    .create_file(name)
                    .unwrap_or_else(|e| panic!("create ascii/{name}: {e}"));
                f.write_all(bytes).expect("write ascii preset");
                f.flush().expect("flush ascii preset");
            }
        }
    }

    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).expect("failed to create output directory");
    }

    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(&output)
        .unwrap_or_else(|e| panic!("failed to create image {}: {e}", output.display()));

    file.set_len(IMAGE_SIZE_BYTES)
        .expect("failed to resize disk image");

    let mut mbr = [0u8; 512];
    let entry = &mut mbr[446..462];
    entry[0] = 0x80; // bootable / active
    entry[4] = 0xEF; // EFI System Partition
    entry[8..12].copy_from_slice(&PART_START_LBA.to_le_bytes());
    entry[12..16].copy_from_slice(&PART_SECTORS.to_le_bytes());
    mbr[510] = 0x55;
    mbr[511] = 0xAA;

    file.seek(SeekFrom::Start(0)).expect("seek mbr");
    file.write_all(&mbr).expect("write mbr");

    file.seek(SeekFrom::Start(PART_START_LBA as u64 * SECTOR_SIZE))
        .expect("seek partition");
    file.write_all(&part_buf).expect("write FAT32 partition");
    file.flush().expect("flush disk image");

    println!("Built UEFI disk image: {}", output.display());
}

fn print_usage() {
    eprintln!(
        "Usage: builder --bootloader <path.efi> --kernel <kernel.elf> [--config <config.toml>] [--wallpaper <wallpaper.bmp>] [--ascii <ascii.txt>] [--output <image.img>]"
    );
}
