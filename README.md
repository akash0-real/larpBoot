# LarpBoot

An open-source, Arch-style customizable UEFI bootloader written in Rust (with a built-in freestanding x86_64 test kernel, **larpOS**).

LarpBoot auto-discovers installed OS loaders across your EFI System Partition (`\EFI\*\*.efi` — Arch, Ubuntu, Fedora, Debian, NixOS, Windows Boot Manager, systemd-boot, and custom `[[entry]]` blocks) with per-OS icons, theme-tinted ASCII art backgrounds, BMP wallpapers, and a live in-bootloader customizer (`C`). Rice it via `~/.config/larpos/`, inside UEFI, or with the desktop `larpboot-customizer` app.

## Workspace Layout

- `larpboot-common/` — `no_std` `BootInfo` handoff ABI and crash-proof `config.toml` parser/serializer. Malformed or missing configs fall back to defaults so a bad edit cannot brick boot.
- `bootloader/` — `x86_64-unknown-uefi` GOP bootloader with cached BMP wallpaper support, zero-lag dirty-flag rendering, `.efi` auto-detection and chainloading, 4 MiB RAM diagnostic, UEFI Firmware Settings reboot, live customizer, boot logs + Easter eggs, and ELF64 kernel loader.
- `kernel/` — `x86_64-unknown-none` kernel linked statically at `0x00200000`, receiving framebuffer, memory map, theme colors, and boot tagline from LarpBoot.
- `builder/` — Pure-Rust MBR + FAT32 UEFI disk image generator (`target/larpos-uefi.img`).
- `customizer/` — Native desktop companion app (`larpboot-customizer`, built with `eframe`/`egui`) with a live interactive boot menu preview and direct read/write support for `~/.config/larpos/config.toml`, `/boot/efi/EFI/LarpBoot/config.toml`, and FAT32 `.img` disk images.
- `themes/` — Drop-in developer and community themes (`larp-night`, `catppuccin-mocha`, `gruvbox-dark`, `tokyo-night`, `nord`, `cyber-neon`, `classic-grub`, `solar-amber`).
- `ascii/` — Drop-in 7-bit ASCII art backgrounds (`default.txt`, `cyber-grid.txt`) rendered with theme-matched gradients behind the boot menu.

## Arch-Style `~/.config/larpos/` Ricing

Just like Hyprland or Waybar dotfiles on Arch, create your personal config folder once:

```bash
./run.sh --init-config
```

That creates `~/.config/larpos/config.toml`. Drop any 24-bit or 32-bit uncompressed `.bmp` image at `~/.config/larpos/wallpaper.bmp` (you can convert any PNG/JPG with `magick wall.png -type TrueColor ~/.config/larpos/wallpaper.bmp` or `ffmpeg -i wall.png ~/.config/larpos/wallpaper.bmp`).

`./run.sh` automatically picks up `~/.config/larpos/config.toml`, `~/.config/larpos/ascii.txt` (falling back to `ascii/default.txt`), and `~/.config/larpos/wallpaper.bmp` every time you run it. You can also override per run on the CLI:

```bash
./run.sh --theme themes/catppuccin-mocha.toml --ascii ascii/cyber-grid.txt
./run.sh --theme themes/catppuccin-mocha.toml --wallpaper ~/Pictures/wall.bmp
```

## Quick Start (QEMU + OVMF)

Prerequisites on Linux:
- Rust nightly (`rustup` reads `rust-toolchain.toml` automatically)
- `qemu-system-x86_64` and `edk2-ovmf` (`/usr/share/edk2/x64/OVMF_CODE.4m.fd`)

Build and boot in QEMU:

```bash
./run.sh
```

Launch the in-OS desktop customizer app:

```bash
cargo run -p customizer
```

---

## Switching from GRUB to LarpBoot (Real UEFI Hardware)

> **Warning:** Read this carefully before modifying your EFI System Partition (ESP).
> - **Do not delete GRUB.** LarpBoot chainloads your existing Linux `.efi` bootloader (Arch/Ubuntu/Fedora GRUB or `systemd-boot`) and Windows Boot Manager (`\EFI\Microsoft\Boot\bootmgfw.efi`). Keeping GRUB intact gives you an instant fallback.
> - **Secure Boot:** `bootloader.efi` is unsigned. Disable Secure Boot in your UEFI firmware settings (or sign `larpbootx64.efi` with your own MOK key via `sbsign`) before booting on bare metal.
> - **Test with `BootNext` first** so a single reboot returns you to GRUB automatically if anything goes wrong.

### One-Command Safe Install (Recommended)

```bash
./install.sh --dry-run   # preview every command first
./install.sh             # installs to ESP & sets one-shot --bootnext (reverts to GRUB next reboot)
./install.sh --set-default  # optional: make LarpBoot permanent default
```

### Manual Install

#### 1. Build the release binaries

```bash
cargo build -p bootloader --target x86_64-unknown-uefi --release
cargo build -p kernel --target x86_64-unknown-none --release
cargo build -p customizer --release
```

### 2. Copy LarpBoot, kernel, config, and wallpaper onto your ESP

Assuming your ESP is mounted at `/boot/efi` (check with `lsblk -o NAME,MOUNTPOINT,FSTYPE | grep -i fat`):

```bash
sudo mkdir -p /boot/efi/EFI/LarpBoot
sudo cp target/x86_64-unknown-uefi/release/bootloader.efi /boot/efi/EFI/LarpBoot/larpbootx64.efi
sudo cp target/x86_64-unknown-none/release/kernel /boot/efi/EFI/LarpBoot/kernel.elf
sudo cp ~/.config/larpos/config.toml /boot/efi/EFI/LarpBoot/config.toml
# Optional wallpaper:
sudo cp ~/.config/larpos/wallpaper.bmp /boot/efi/EFI/LarpBoot/wallpaper.bmp
```

Install the companion customizer binary:

```bash
sudo cp target/release/larpboot-customizer /usr/local/bin/larpboot-customizer
```

### 3. Register LarpBoot in UEFI with `efibootmgr`

Find your ESP disk and partition number (`findmnt -no SOURCE /boot/efi`), then register LarpBoot:

```bash
sudo efibootmgr --create \
  --disk /dev/nvme0n1 \
  --part 1 \
  --label "LarpBoot" \
  --loader '\EFI\LarpBoot\larpbootx64.efi'
```

### 4. Test once safely with `BootNext`

```bash
efibootmgr                       # find LarpBoot's BootXXXX number, e.g. 0005
sudo efibootmgr --bootnext 0005  # boots LarpBoot once, reverts to GRUB next reboot
sudo reboot
```

### 5. Make LarpBoot default (keeping GRUB as fallback)

```bash
# Example: LarpBoot = 0005, GRUB = 0002, Windows = 0001
sudo efibootmgr --bootorder 0005,0002,0001
```

To switch back to GRUB anytime:

```bash
sudo efibootmgr --bootorder 0002,0005,0001
```

## Configuration Reference (`config.toml`)

```toml
preset = "larp-night"          # classic-grub | larp-night | cyber-neon | solar-amber | mono-paper
bg = "#0D1117"
panel_bg = "#161B22"
fg = "#E6EDF3"
muted = "#8B949E"
accent = "#58A6FF"
accent_fg = "#0D1117"
border = "#30363D"
selection_style = "pill"       # solid-bar | pill | underline | outline-glow
nav_behavior = "wrap"          # wrap | clamp
timeout_secs = 8               # 0 disables autoboot countdown
animation_speed = 3            # 1 (slow) to 5 (fast)
show_border = true
show_kernel_logs = true
easter_egg_mode = "random"     # random | sequential | off
easter_egg_index = 0
custom_easter_egg = "Loading the greatness..."
wallpaper = "wallpaper.bmp"    # 24-bit/32-bit uncompressed BMP in /EFI/LarpBoot/
wallpaper_dim = 35             # 0-90% dark overlay so text stays readable
ascii_bg = "ascii.txt"         # 7-bit ASCII art file in /EFI/LarpBoot/ ("" disables)
ascii_opacity = 40             # 0-100% theme-tinted ASCII visibility
default_entry = ""             # Pin default OS by title (e.g. "Arch Linux" or "Windows Boot Manager")

# Optional custom EFI entries (LarpBoot also auto-scans \EFI\*\*.efi dynamically)
[[entry]]
title = "Arch Linux (Zen)"
path = "\\EFI\\arch\\vmlinuz-linux-zen.efi"
```
