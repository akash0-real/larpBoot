# ToyBoot Themes & Customization (`themes/`)

Every `.toml` file in this folder is a drop-in ToyBoot configuration you can boot in QEMU, edit in `toyboot-customizer`, or install directly onto your EFI System Partition (`/boot/efi/EFI/ToyBoot/config.toml`).

## Included Themes

| File | Vibe | Selection Style |
| --- | --- | --- |
| `toy-night.toml` | Default dark slate + sky blue | `pill` |
| `classic-grub.toml` | Classic monochrome GRUB | `solid-bar` |
| `cyber-neon.toml` | Deep indigo + cyber mint glow | `outline-glow` |
| `gruvbox-dark.toml` | Retro warm Gruvbox palette | `solid-bar` |
| `catppuccin-mocha.toml` | Pastel mauve on deep mocha | `pill` |
| `tokyo-night.toml` | Night-sky indigo + electric blue | `outline-glow` |
| `nord.toml` | Arctic frost + polar blue | `underline` |
| `solar-amber.toml` | Warm amber CRT terminal | `underline` |

## Try Any Theme in QEMU

```bash
./run.sh --theme themes/catppuccin-mocha.toml
```

Or use the desktop customizer to tweak a theme live with a preview:

```bash
cargo run -p customizer
```

Set the target path in the top bar to `themes/my-theme.toml` (or `target/toyos-uefi.img`) and click **Save**.

## Install a Theme on Real Hardware

Copy any theme file over your ESP config:

```bash
sudo cp themes/tokyo-night.toml /boot/efi/EFI/ToyBoot/config.toml
```

## Create & Contribute Your Own Theme

1. Copy any existing file:
   ```bash
   cp themes/toy-night.toml themes/my-theme.toml
   ```
2. Edit colors (`#RRGGBB`), `selection_style` (`solid-bar`, `pill`, `underline`, `outline-glow`), `nav_behavior` (`wrap`, `clamp`), `timeout_secs` (`0`–`60`), `animation_speed` (`1`–`5`), `show_border`, `show_kernel_logs`, `easter_egg_mode` (`random`, `sequential`, `off`), and `custom_easter_egg`.
3. Test it live:
   ```bash
   ./run.sh --theme themes/my-theme.toml
   ```
4. Open a PR adding `themes/my-theme.toml`. Unknown keys or bad values are safely ignored by ToyBoot's parser, so a broken theme can never brick a machine.
