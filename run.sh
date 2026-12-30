#!/usr/bin/env bash
set -euo pipefail

OVMF_CODE="${OVMF_CODE:-/usr/share/edk2/x64/OVMF_CODE.4m.fd}"
OVMF_VARS_SRC="${OVMF_VARS_SRC:-/usr/share/edk2/x64/OVMF_VARS.4m.fd}"
OVMF_VARS_LOCAL="target/OVMF_VARS.4m.fd"
THEME_CONFIG="${THEME:-}"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --theme|-t)
      THEME_CONFIG="${2:?missing path after --theme}"
      shift 2
      ;;
    -h|--help)
      echo "Usage: ./run.sh [--theme themes/<name>.toml]"
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      echo "Usage: ./run.sh [--theme themes/<name>.toml]" >&2
      exit 1
      ;;
  esac
done

cargo build -p bootloader --target x86_64-unknown-uefi --release
cargo build -p kernel --target x86_64-unknown-none --release

BUILDER_ARGS=(
  --bootloader target/x86_64-unknown-uefi/release/bootloader.efi
  --kernel target/x86_64-unknown-none/release/kernel
  --output target/toyos-uefi.img
)
if [[ -n "$THEME_CONFIG" ]]; then
  BUILDER_ARGS+=(--config "$THEME_CONFIG")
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
  -drive format=raw,file=target/toyos-uefi.img \
  -serial stdio
