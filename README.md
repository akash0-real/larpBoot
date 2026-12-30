# Toy OS & ToyBoot

A freestanding x86_64 OS kernel and a customizable UEFI bootloader (**ToyBoot**) written in Rust.

ToyBoot keeps the familiar GRUB layout (Toy OS, Linux, Windows Boot Manager, Memory Test, UEFI Firmware Settings) and adds **Customize your bootloader** at the bottom so you can change themes, colors, button interaction styles, and boot Easter eggs directly from the boot menu or from inside your OS.

## Workspace Layout

- `toyboot-common/` — `no_std` `BootInfo` handoff ABI and crash-proof `config.toml` parser/serializer. Malformed or missing configs fall back to built-in defaults so a bad edit cannot brick boot.
- `bootloader/` — `x86_64-unknown-uefi` GOP bootloader with double-buffered rendering, `.efi` auto-detection and chainloading, 4 MiB RAM diagnostic, UEFI Firmware Settings reboot, live customizer, boot logs + Easter eggs, and ELF64 kernel loader.
- `kernel/` — `x86_64-unknown-none` kernel linked statically at `0x00200000`, receiving framebuffer, memory map, theme colors, and boot tagline from ToyBoot.
- `builder/` — Pure-Rust MBR + FAT32 UEFI disk image generator (`target/toyos-uefi.img`).
- `customizer/` — Native desktop companion app (`toyboot-customizer`, built with `eframe`/`egui`) with a live interactive boot menu preview and direct read/write support for both `config.toml` and FAT32 `.img` disk images.
- `themes/` — Drop-in community and developer theme files (`catppuccin-mocha`, `gruvbox-dark`, `tokyo-night`, `nord`, `cyber-neon`, `classic-grub`, etc.) plus a guide for creating your own.

## Quick Start (QEMU + OVMF)

Prerequisites on Linux:
- Rust nightly (`rustup` reads `rust-toolchain.toml` automatically)
- `qemu-system-x86_64` and `edk2-ovmf` (`/usr/share/edk2/x64/OVMF_CODE.4m.fd`)

Build and boot in QEMU:

```bash
./run.sh
# Or boot directly with any theme from themes/:
./run.sh --theme themes/catppuccin-mocha.toml
```

Launch the in-OS companion customizer app:

```bash
cargo run -p customizer
```

Point the customizer's target path at `target/toyos-uefi.img` (or `/boot/efi/EFI/ToyBoot/config.toml`), edit your theme/buttons/Easter eggs, click **Save**, and re-run `./run.sh`.

---

## Switching from GRUB to ToyBoot (Real UEFI Hardware)

> **Warning:** Read this carefully before modifying your EFI System Partition (ESP).
> - **Do not delete GRUB.** ToyBoot chainloads your existing Linux `.efi` bootloader (GRUB or `systemd-boot`) and Windows Boot Manager (`\EFI\Microsoft\Boot\bootmgfw.efi`). Keeping GRUB intact gives you an instant fallback.
> - **Secure Boot:** `bootloader.efi` is unsigned. Disable Secure Boot in your UEFI firmware settings (or sign `toybootx64.efi` with your own MOK key via `sbsign`) before booting on bare metal.
> - **Test with `BootNext` first** so a single reboot returns you to GRUB automatically if anything goes wrong.

### 1. Build the release binaries

```bash
cargo build -p bootloader --target x86_64-unknown-uefi --release
cargo build -p kernel --target x86_64-unknown-none --release
cargo build -p customizer --release
```

### 2. Find your EFI System Partition (ESP)

Check where your ESP is mounted (usually `/boot/efi` or `/efi`):

```bash
lsblk -o NAME,MOUNTPOINT,FSTYPE,PARTTYPE | grep -i fat
```

The commands below assume `/boot/efi`. Replace `/boot/efi` with `/efi` or `/boot` if your distro mounts the ESP there.

### 3. Copy ToyBoot and Toy OS onto the ESP

```bash
sudo mkdir -p /boot/efi/EFI/ToyBoot
sudo cp target/x86_64-unknown-uefi/release/bootloader.efi /boot/efi/EFI/ToyBoot/toybootx64.efi
sudo cp target/x86_64-unknown-none/release/kernel /boot/efi/EFI/ToyBoot/kernel.elf
```

Optionally install the companion customizer binary so you can tweak ToyBoot anytime from Linux:

```bash
sudo cp target/release/toyboot-customizer /usr/local/bin/toyboot-customizer
```

### 4. Register ToyBoot in UEFI with `efibootmgr`

First, find the disk and partition number of your ESP (for example `/dev/nvme0n1` partition `1`, or `/dev/sda` partition `1`):

```bash
findmnt -no SOURCE /boot/efi
```

Create a new UEFI boot entry pointing to ToyBoot (replace `/dev/nvme0n1` and `1` with your disk and partition number):

```bash
sudo efibootmgr --create \
  --disk /dev/nvme0n1 \
  --part 1 \
  --label "ToyBoot" \
  --loader '\EFI\ToyBoot\toybootx64.efi'
```

Verify the new entry and note its 4-digit hex `BootXXXX` number (plus your existing GRUB entry number):

```bash
efibootmgr
```

### 5. Test once safely with `BootNext`

Suppose `ToyBoot` is `Boot0005`. Set it for **the next reboot only**:

```bash
sudo efibootmgr --bootnext 0005
sudo reboot
```

On reboot, ToyBoot will open:
- Select **Linux** to chainload your existing GRUB / `systemd-boot` and boot into Linux.
- Select **Windows Boot Manager** to chainload Windows (if dual-booting).
- Select **Toy OS** to boot the Toy OS kernel.
- Select **Customize your bootloader** (or press `C`) to edit your theme and press `S` to save `/boot/efi/EFI/ToyBoot/config.toml`.

### 6. Make ToyBoot your default bootloader

Once `BootNext` works and you can boot Linux through ToyBoot, put ToyBoot first in `BootOrder` (keeping GRUB second as fallback):

```bash
# Example: ToyBoot = 0005, GRUB = 0002, Windows = 0001
sudo efibootmgr --bootorder 0005,0002,0001
```

### 7. Customizing from inside Linux

Run the companion app with write access to the ESP config:

```bash
sudo toyboot-customizer
```

Set the target path in the top bar to `/boot/efi/EFI/ToyBoot/config.toml`, adjust colors, selection style, navigation wrap/clamp, timeout, or Easter eggs, and click **Save**.

### 8. Switching back to GRUB

At any time, either pick GRUB from your motherboard's UEFI boot menu (`F12`/`F8`/`Esc` at power-on), or put GRUB first again from Linux:

```bash
sudo efibootmgr --bootorder 0002,0005,0001
```

To remove the ToyBoot UEFI entry completely:

```bash
sudo efibootmgr --bootnum 0005 --delete-bootnum
sudo rm -rf /boot/efi/EFI/ToyBoot
```

## Configuration Reference (`\EFI\ToyBoot\config.toml`)

```toml
preset = "toy-night"           # classic-grub | toy-night | cyber-neon | solar-amber | mono-paper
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
```
