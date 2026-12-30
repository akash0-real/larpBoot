# Changelog

## [0.1.1](https://github.com/akash0-real/larpOS/compare/v0.1.0...v0.1.1) (2026-12-30)


### Features

* **bootloader:** add ToyBoot UEFI bootloader with live customizer, memtest, and ELF64 loader ([70a0317](https://github.com/akash0-real/larpOS/commit/70a03179efe4077819839c6314269e8a1f643977))
* **common:** add toyboot-common crate with BootInfo ABI and crash-proof config ([043c206](https://github.com/akash0-real/larpOS/commit/043c20641ffbafda8913c3a933b45174f3295c86))
* **customizer:** add egui 0.38 desktop companion app and fix security workflow permissions ([c514d80](https://github.com/akash0-real/larpOS/commit/c514d80171f4c33d8109792d76f1dcc024558c92))
* **kernel,builder:** wire kernel to ToyBoot handoff and build MBR/FAT32 UEFI disk images ([d29c5ba](https://github.com/akash0-real/larpOS/commit/d29c5baeb44c06bbb7912e924e3c0672975cec93))
* **themes:** add themes/ folder for developer & community bootloader customization ([f9b0408](https://github.com/akash0-real/larpOS/commit/f9b04081476abdbde74e939b413e4fe29f8f2e78))
* **themes:** add themes/ folder with Linux-style presets and --theme flag in run.sh ([14246ae](https://github.com/akash0-real/larpOS/commit/14246aec430a27cf3c6a385076955d1efc63d8d3))
* ToyBoot customizable UEFI bootloader, ELF64 kernel handoff, and companion customizer app ([af6346a](https://github.com/akash0-real/larpOS/commit/af6346a51ad0cfd16ac572b38c7db36803733073))


### Bug Fixes

* **bootloader:** fix freeze/crash when opening Customize your bootloader or Memory Test ([8213648](https://github.com/akash0-real/larpOS/commit/8213648c4940668ae83697e02da3be6b40606977))
* **bootloader:** release UEFI Input protocol lock before opening customizer or memtest ([e1050f2](https://github.com/akash0-real/larpOS/commit/e1050f29edc2d660bb7f04ca6338fda131656588))
* **ci:** configure release-please for Cargo virtual workspace ([b592ea6](https://github.com/akash0-real/larpOS/commit/b592ea6768f02b6540e3cfa168cd4ba139d196e1))
* **ci:** configure release-please for Cargo virtual workspace ([a1c4e3d](https://github.com/akash0-real/larpOS/commit/a1c4e3d9932d57329f23b2a9229156109476ab21))
