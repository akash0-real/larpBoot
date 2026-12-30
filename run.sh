#!/usr/bin/env bash
set -euo pipefail

OVMF_CODE="${OVMF_CODE:-/usr/share/edk2/x64/OVMF_CODE.4m.fd}"
OVMF_VARS_SRC="${OVMF_VARS_SRC:-/usr/share/edk2/x64/OVMF_VARS.4m.fd}"
OVMF_VARS_LOCAL="target/OVMF_VARS.4m.fd"

cargo build -p bootloader --target x86_64-unknown-uefi --release
cargo build -p kernel --target x86_64-unknown-none --release

cargo run -p builder -- \
  --bootloader target/x86_64-unknown-uefi/release/bootloader.efi \
  --kernel target/x86_64-unknown-none/release/kernel \
  --output target/toyos-uefi.img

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
