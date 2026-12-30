# LarpBoot Themes & `~/.config/larpos/` Ricing

Every `.toml` file in this folder is a drop-in LarpBoot configuration you can boot in QEMU, copy into `~/.config/larpos/config.toml`, edit in `larpboot-customizer`, or install onto `/boot/efi/EFI/LarpBoot/config.toml`.

## Included Themes

| File | Vibe | Selection Style |
| --- | --- | --- |
| `larp-night.toml` | Default dark slate + sky blue | `pill` |
| `classic-grub.toml` | Classic monochrome GRUB | `solid-bar` |
| `cyber-neon.toml` | Deep indigo + cyber mint glow | `outline-glow` |
| `gruvbox-dark.toml` | Retro warm Gruvbox palette | `solid-bar` |
| `catppuccin-mocha.toml` | Pastel mauve on deep mocha | `pill` |
| `tokyo-night.toml` | Night-sky indigo + electric blue | `outline-glow` |
| `nord.toml` | Arctic frost + polar blue | `underline` |
| `solar-amber.toml` | Warm amber CRT terminal | `underline` |

## Arch-Style `~/.config/larpos/` Workflow

1. Initialize your personal config folder:
   ```bash
   ./run.sh --init-config
   ```
2. Copy any theme you like into `~/.config/larpos/config.toml`:
   ```bash
   cp themes/catppuccin-mocha.toml ~/.config/larpos/config.toml
   ```
3. Add a wallpaper (24-bit or 32-bit uncompressed BMP):
   ```bash
   ffmpeg -i ~/Pictures/wallpaper.png ~/.config/larpos/wallpaper.bmp
   ```
4. Boot it in QEMU (automatically loads `~/.config/larpos/`):
   ```bash
   ./run.sh
   ```

Or test any theme/wallpaper directly on the CLI without touching `~/.config/larpos/`:

```bash
./run.sh --theme themes/tokyo-night.toml --wallpaper ~/Pictures/wall.bmp
```

## Contributing a Theme

1. Copy an existing theme (`cp themes/larp-night.toml themes/my-theme.toml`).
2. Customize colors, `selection_style`, `nav_behavior`, `wallpaper_dim`, and `custom_easter_egg`.
3. Test with `./run.sh --theme themes/my-theme.toml`.
4. Open a PR adding `themes/my-theme.toml`.
