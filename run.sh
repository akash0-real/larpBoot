#!/usr/bin/env bash
set -euo pipefail

OVMF_CODE="${OVMF_CODE:-/usr/share/edk2/x64/OVMF_CODE.4m.fd}"
OVMF_VARS_SRC="${OVMF_VARS_SRC:-/usr/share/edk2/x64/OVMF_VARS.4m.fd}"
OVMF_VARS_LOCAL="target/OVMF_VARS.4m.fd"
USER_CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/larpos"
THEME_CONFIG="${THEME:-}"
WALLPAPER_PATH="${WALLPAPER:-}"
ASCII_PATH="${ASCII_BG:-}"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --theme|-t)
      THEME_CONFIG="${2:?missing path after --theme}"
      shift 2
      ;;
    --wallpaper|-w)
      WALLPAPER_PATH="${2:?missing path after --wallpaper}"
      shift 2
      ;;
    --ascii|-a)
      ASCII_PATH="${2:?missing path after --ascii}"
      shift 2
      ;;
    --init-config)
      mkdir -p "$USER_CONFIG_DIR"
      if [ ! -f "$USER_CONFIG_DIR/config.toml" ]; then
        cp themes/larp-night.toml "$USER_CONFIG_DIR/config.toml"
        echo "Created $USER_CONFIG_DIR/config.toml"
      else
        echo "Already exists: $USER_CONFIG_DIR/config.toml"
      fi
      if [ ! -f "$USER_CONFIG_DIR/ascii.txt" ] && [ -f "ascii/default.txt" ]; then
        cp ascii/default.txt "$USER_CONFIG_DIR/ascii.txt"
        echo "Created $USER_CONFIG_DIR/ascii.txt"
      fi
      echo "Edit $USER_CONFIG_DIR/ascii.txt for custom ASCII art, or drop wallpaper.bmp for a BMP wallpaper."
      exit 0
      ;;
    -h|--help)
      echo "Usage: ./run.sh [--theme <file.toml>] [--wallpaper <file.bmp>] [--ascii <file.txt>] [--init-config]"
      echo "Automatically picks up ~/.config/larpos/{config.toml,wallpaper.bmp,ascii.txt} when present."
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      echo "Usage: ./run.sh [--theme <file.toml>] [--wallpaper <file.bmp>] [--ascii <file.txt>] [--init-config]" >&2
      exit 1
      ;;
  esac
done

# Auto-load Arch-style ~/.config/larpos/ unless overridden on CLI
if [[ -z "$THEME_CONFIG" && -f "$USER_CONFIG_DIR/config.toml" ]]; then
  THEME_CONFIG="$USER_CONFIG_DIR/config.toml"
fi
if [[ -z "$WALLPAPER_PATH" && -f "$USER_CONFIG_DIR/wallpaper.bmp" ]]; then
  WALLPAPER_PATH="$USER_CONFIG_DIR/wallpaper.bmp"
fi
if [[ -z "$ASCII_PATH" ]]; then
  if [[ -f "$USER_CONFIG_DIR/ascii.txt" ]]; then
    ASCII_PATH="$USER_CONFIG_DIR/ascii.txt"
  elif [[ -f "ascii/default.txt" ]]; then
    ASCII_PATH="ascii/default.txt"
  fi
fi

cargo build -p bootloader --target x86_64-unknown-uefi --release
cargo build -p kernel --target x86_64-unknown-none --release

BUILDER_ARGS=(
  --bootloader target/x86_64-unknown-uefi/release/bootloader.efi
  --kernel target/x86_64-unknown-none/release/kernel
  --output target/larpos-uefi.img
)
if [[ -n "$THEME_CONFIG" ]]; then
  BUILDER_ARGS+=(--config "$THEME_CONFIG")
fi
if [[ -n "$WALLPAPER_PATH" ]]; then
  BUILDER_ARGS+=(--wallpaper "$WALLPAPER_PATH")
fi
if [[ -n "$ASCII_PATH" ]]; then
  BUILDER_ARGS+=(--ascii "$ASCII_PATH")
fi
if [[ -d "ascii" ]]; then
  BUILDER_ARGS+=(--ascii-dir ascii)
fi

cargo run -p builder -- "${BUILDER_ARGS[@]}"

if [ ! -f "$OVMF_VARS_LOCAL" ]; then
  cp "$OVMF_VARS_SRC" "$OVMF_VARS_LOCAL"
fi

exec qemu-system-x86_64 \
  -machine q35 \
  -m 256M \
  -drive if=pflash,format=raw,readonly=on,file="$OVMF_CODE" \
  -drive if=pflash,format=raw,file="$OVMF_VARS_LOCAL" \
  -drive format=raw,file=target/larpos-uefi.img \
  -serial stdio
