# LarpBoot ASCII Art Backgrounds

Drop any plain-text ASCII art file (`.txt`) in this folder to use it as a theme-tinted bootloader background.

## Rules for Crisp UEFI Rendering

- Use standard printable 7-bit ASCII characters (`0x20..=0x7E`), since LarpBoot renders with an embedded 8x8 bitmap font.
- Target **70–78 columns** and **42–48 rows** so LarpBoot auto-scales 2x to fill 1280x800 edge-to-edge while still fitting 800x600 cleanly at 1x.
- Color is automatically derived from your active theme (`bg`, `accent`, `muted`) and `ascii_opacity` (0–100%).

## Included Presets

| File | Style |
| --- | --- |
| `default.txt` | Orbital horizon, twin alpine peaks, and wireframe perspective grid |
| `cyber-grid.txt` | Technical BIOS schematic frame with edge telemetry blocks |

## Quick Usage

Test any ASCII file directly in QEMU:

```bash
./run.sh --ascii ascii/default.txt
./run.sh --theme themes/cyber-neon.toml --ascii ascii/cyber-grid.txt
```

Or drop your own art into your personal config directory:

```bash
./run.sh --init-config
cp my-art.txt ~/.config/larpos/ascii.txt
./run.sh
```

Configure opacity or disable it in `config.toml`:

```toml
ascii_bg = "ascii.txt"   # set to "" to disable
ascii_opacity = 40       # 0-100% tint strength against theme bg
```
