# Changelog

## [0.1.2](https://github.com/akash0-real/larpBoot/compare/v0.1.1...v0.1.2) (2027-01-01)


### Features

* **bootloader:** add single-pass dynamic EFI scanner, handle-direct chainload, and scrollable menu ([b69b192](https://github.com/akash0-real/larpBoot/commit/b69b1926978dd2519f863c647477b422e8c4ce83))
* **config:** add default_entry and [[entry]] custom boot entries ([503f804](https://github.com/akash0-real/larpBoot/commit/503f804cf9fd4bdb874c356b212b56309c50a7b3))
* dynamic EFI discovery, custom entries, safe installer, OS icons & live ASCII switcher ([44b9326](https://github.com/akash0-real/larpBoot/commit/44b9326d9bc54c27d265ba51918a7183d7d6b7bf))
* **installer:** add safe one-command install.sh with --bootnext and --dry-run ([5e71b65](https://github.com/akash0-real/larpBoot/commit/5e71b65e4ad124314d73f08697b9544d6ef28abb))
* **tooling:** wire default_entry and 4096-byte config serialization in builder/customizer ([9c84e3a](https://github.com/akash0-real/larpBoot/commit/9c84e3aef90bbd7aad2a39c5f5b78aeed6983705))
* **ui:** add 16x16 OS entry icons and live in-bootloader ASCII preset switcher ([f19e645](https://github.com/akash0-real/larpBoot/commit/f19e64567182662fbe346e1ba1921126621b448e))

## [0.1.1](https://github.com/akash0-real/larpBoot/compare/v0.1.0...v0.1.1) (2027-01-01)


### Features

* **bootloader:** add ToyBoot UEFI bootloader with live customizer, memtest, and ELF64 loader ([70a0317](https://github.com/akash0-real/larpBoot/commit/70a03179efe4077819839c6314269e8a1f643977))
* **bootloader:** render theme-tinted ASCII art background with live opacity control ([ff4c6dd](https://github.com/akash0-real/larpBoot/commit/ff4c6dd6ed171600ef0bc95878baea7342569142))
* **common:** add toyboot-common crate with BootInfo ABI and crash-proof config ([043c206](https://github.com/akash0-real/larpBoot/commit/043c20641ffbafda8913c3a933b45174f3295c86))
* **config:** add scalable ascii/ folder and ascii_bg config fields ([74a9cc6](https://github.com/akash0-real/larpBoot/commit/74a9cc65867f680530b85429a1ed054bf2a12378))
* **customizer:** add egui 0.38 desktop companion app and fix security workflow permissions ([c514d80](https://github.com/akash0-real/larpBoot/commit/c514d80171f4c33d8109792d76f1dcc024558c92))
* **kernel,builder:** wire kernel to ToyBoot handoff and build MBR/FAT32 UEFI disk images ([d29c5ba](https://github.com/akash0-real/larpBoot/commit/d29c5baeb44c06bbb7912e924e3c0672975cec93))
* rebrand to larpOS / LarpBoot, zero-lag menu, BMP wallpapers & ~/.config/larpos ricing ([310602f](https://github.com/akash0-real/larpBoot/commit/310602fb1a87f982346866c3befad848e2bb07ff))
* rebrand to larpOS/LarpBoot, eliminate menu lag, add BMP wallpapers & ~/.config/larpos ricing ([e2d57b7](https://github.com/akash0-real/larpBoot/commit/e2d57b7dd20fa773a2f0993f83252a111e669caf))
* **themes:** add themes/ folder for developer & community bootloader customization ([f9b0408](https://github.com/akash0-real/larpBoot/commit/f9b04081476abdbde74e939b413e4fe29f8f2e78))
* **themes:** add themes/ folder with Linux-style presets and --theme flag in run.sh ([14246ae](https://github.com/akash0-real/larpBoot/commit/14246aec430a27cf3c6a385076955d1efc63d8d3))
* **tooling:** wire --ascii flag in builder/run.sh and live ASCII preview in customizer ([f56b30f](https://github.com/akash0-real/larpBoot/commit/f56b30f6fda0620640f70a357424383528e2855c))
* ToyBoot customizable UEFI bootloader, ELF64 kernel handoff, and companion customizer app ([af6346a](https://github.com/akash0-real/larpBoot/commit/af6346a51ad0cfd16ac572b38c7db36803733073))
* **ui:** add customizable ASCII art backgrounds & scalable ascii/ folder ([4a0411c](https://github.com/akash0-real/larpBoot/commit/4a0411c9b80c8d48d8106a24ec2e521f24b0fe61))


### Bug Fixes

* **bootloader:** fix freeze/crash when opening Customize your bootloader or Memory Test ([8213648](https://github.com/akash0-real/larpBoot/commit/8213648c4940668ae83697e02da3be6b40606977))
* **bootloader:** release UEFI Input protocol lock before opening customizer or memtest ([e1050f2](https://github.com/akash0-real/larpBoot/commit/e1050f29edc2d660bb7f04ca6338fda131656588))
* **ci:** configure release-please for Cargo virtual workspace ([b592ea6](https://github.com/akash0-real/larpBoot/commit/b592ea6768f02b6540e3cfa168cd4ba139d196e1))
* **ci:** configure release-please for Cargo virtual workspace ([a1c4e3d](https://github.com/akash0-real/larpBoot/commit/a1c4e3d9932d57329f23b2a9229156109476ab21))
* **ci:** switch PR labeler to pull_request event with issues:write permission ([2fc9c3d](https://github.com/akash0-real/larpBoot/commit/2fc9c3df2adf8402a925903fe07591cddad38f48))
* **security:** bump zbus to &gt;=5.19.3 for RUSTSEC-2026-0752 ([ead0913](https://github.com/akash0-real/larpBoot/commit/ead0913750239aa37499d3bc848ae11036b97fc4))


### Performance Improvements

* dirty-row VRAM present, fixed-point BMP scaling, single-pass ESP discovery, 64-bit fb clear ([0f10e92](https://github.com/akash0-real/larpBoot/commit/0f10e9249ba6757c47db413509d0106531fcfbb5))
* optimize bootloader rendering, ESP discovery, BMP scaling, and kernel framebuffer ([4961449](https://github.com/akash0-real/larpBoot/commit/49614491933127a7a5af36495792c86cf6345434))
