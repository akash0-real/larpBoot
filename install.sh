#!/usr/bin/env bash
set -euo pipefail

# Safe LarpBoot UEFI installer.
# Defaults to --bootnext (one-shot test that reverts to GRUB on next reboot).

ESP_DIR=""
USER_CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/larpos"
SET_DEFAULT=0
NO_BUILD=0
DRY_RUN=0

usage() {
  cat <<'EOF'
Usage: ./install.sh [OPTIONS]

Options:
  --esp <path>       Mount point of EFI System Partition (auto-detected: /boot/efi, /efi, /boot)
  --set-default      Make LarpBoot the default UEFI BootOrder entry (default: safe one-shot --bootnext)
  --no-build         Skip cargo release build and use existing binaries in target/
  --dry-run          Print every command without modifying your ESP or UEFI NVRAM
  -h, --help         Show this help
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --esp) ESP_DIR="${2:?missing path after --esp}"; shift 2 ;;
    --set-default) SET_DEFAULT=1; shift ;;
    --no-build) NO_BUILD=1; shift ;;
    --dry-run) DRY_RUN=1; shift ;;
    -h|--help) usage; exit 0 ;;
    *) echo "Unknown option: $1" >&2; usage >&2; exit 1 ;;
  esac
done

run() {
  if [[ "$DRY_RUN" -eq 1 ]]; then
    printf '[dry-run] %s\n' "$*"
  else
    "$@"
  fi
}

detect_esp() {
  for candidate in /boot/efi /efi /boot; do
    if [[ -d "$candidate/EFI" ]]; then
      echo "$candidate"
      return 0
    fi
  done
  return 1
}

if [[ -z "$ESP_DIR" ]]; then
  if ESP_DIR="$(detect_esp)"; then
    echo "Detected ESP at: $ESP_DIR"
  elif [[ "$DRY_RUN" -eq 1 ]]; then
    ESP_DIR="/boot/efi"
    echo "[dry-run] No mounted ESP found; assuming $ESP_DIR"
  else
    echo "Error: Could not auto-detect mounted EFI System Partition (/boot/efi, /efi, /boot)." >&2
    echo "Pass --esp <mountpoint> explicitly." >&2
    exit 1
  fi
fi

if [[ "$NO_BUILD" -eq 0 ]]; then
  run cargo build -p bootloader --target x86_64-unknown-uefi --release
  run cargo build -p kernel --target x86_64-unknown-none --release
fi

BOOTLOADER_EFI="target/x86_64-unknown-uefi/release/bootloader.efi"
KERNEL_ELF="target/x86_64-unknown-none/release/kernel"
TARGET_DIR="$ESP_DIR/EFI/LarpBoot"

if [[ "$DRY_RUN" -eq 0 ]]; then
  [[ -f "$BOOTLOADER_EFI" ]] || { echo "Missing $BOOTLOADER_EFI" >&2; exit 1; }
  [[ -f "$KERNEL_ELF" ]] || { echo "Missing $KERNEL_ELF" >&2; exit 1; }
fi

CONFIG_SRC="$USER_CONFIG_DIR/config.toml"
[[ -f "$CONFIG_SRC" ]] || CONFIG_SRC="themes/larp-night.toml"

ASCII_SRC="$USER_CONFIG_DIR/ascii.txt"
[[ -f "$ASCII_SRC" ]] || ASCII_SRC="ascii/default.txt"

run sudo mkdir -p "$TARGET_DIR/ascii"
run sudo cp "$BOOTLOADER_EFI" "$TARGET_DIR/larpbootx64.efi"
run sudo cp "$KERNEL_ELF" "$TARGET_DIR/kernel.elf"
run sudo cp "$CONFIG_SRC" "$TARGET_DIR/config.toml"

if [[ -f "$ASCII_SRC" ]]; then
  run sudo cp "$ASCII_SRC" "$TARGET_DIR/ascii.txt"
fi
for preset in ascii/*.txt; do
  [[ -f "$preset" ]] && run sudo cp "$preset" "$TARGET_DIR/ascii/$(basename "$preset")"
done
if [[ -f "$USER_CONFIG_DIR/wallpaper.bmp" ]]; then
  run sudo cp "$USER_CONFIG_DIR/wallpaper.bmp" "$TARGET_DIR/wallpaper.bmp"
fi

if ! command -v efibootmgr >/dev/null 2>&1; then
  echo "Files copied to $TARGET_DIR. Install 'efibootmgr' to register LarpBoot in UEFI NVRAM."
  exit 0
fi

# Resolve backing block device and partition number for efibootmgr.
ESP_DEV="$(findmnt -no SOURCE "$ESP_DIR" 2>/dev/null || true)"
if [[ -z "$ESP_DEV" ]]; then
  if [[ "$DRY_RUN" -eq 1 ]]; then
    DISK="/dev/nvme0n1"
    PART="1"
  else
    echo "Error: Could not resolve block device for $ESP_DIR via findmnt." >&2
    exit 1
  fi
else
  PKNAME="$(lsblk -no PKNAME "$ESP_DEV" | head -n1)"
  DISK="/dev/$PKNAME"
  PART="$(lsblk -no PARTN "$ESP_DEV" | head -n1)"
fi

EXISTING_NUM="$(efibootmgr 2>/dev/null | awk '/LarpBoot/{gsub(/[^0-9A-Fa-f]/,"",$1); print $1; exit}' || true)"
if [[ -z "$EXISTING_NUM" ]]; then
  run sudo efibootmgr --create \
    --disk "$DISK" \
    --part "$PART" \
    --label "LarpBoot" \
    --loader '\EFI\LarpBoot\larpbootx64.efi'
  EXISTING_NUM="$(efibootmgr 2>/dev/null | awk '/LarpBoot/{gsub(/[^0-9A-Fa-f]/,"",$1); print $1; exit}' || true)"
fi

if [[ "$SET_DEFAULT" -eq 1 ]]; then
  echo "LarpBoot registered as UEFI boot entry (${EXISTING_NUM:-new})."
  echo "Note: Your existing GRUB/Windows entries remain intact as fallback."
else
  if [[ -n "$EXISTING_NUM" ]]; then
    run sudo efibootmgr --bootnext "$EXISTING_NUM"
    echo "Set BootNext to LarpBoot ($EXISTING_NUM). Next reboot tests LarpBoot once, then reverts."
  elif [[ "$DRY_RUN" -eq 1 ]]; then
    echo "[dry-run] sudo efibootmgr --bootnext <BootXXXX>"
  fi
fi
