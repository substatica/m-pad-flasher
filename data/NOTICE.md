# Bundled files

From [m-bootloader](https://github.com/jvitkauskas/m-bootloader), MIT License,
(c) 2026 Julius Vitkauskas:

| File | What | Release file |
| --- | --- | --- |
| `bootloader-fm1.boot` | m-bootloader for the FM-1 | `fm1-uboot.boot`, [v3.1](https://github.com/jvitkauskas/m-bootloader/releases/tag/v3.1) |
| `bootloader-smk37.boot` | m-bootloader for the SMK-37 Pro / Elite | `smk37-uboot.boot`, [v3.1](https://github.com/jvitkauskas/m-bootloader/releases/tag/v3.1) |
| `mflr-loader-a.bin`, `mflr-loader-b.bin` | the flash loader (1.5) M-Flasher runs on the chip, for RAM `0x01C20000` and `0x01C28000` | the same names, [v3.1](https://github.com/jvitkauskas/m-bootloader/releases/tag/v3.1) |

The files are byte-identical to that release's (its `SHA256SUMS`).

From [Pocket Pad FM-1](https://github.com/substatica/pocket-pad-fm1), MIT License, (c) 2026 substatica, with the raw
SPI flash driver of [open-smc-pad-pocket](https://github.com/DRCRecoveryData/open-smc-pad-pocket) (MIT):

| File | What | Built from |
| --- | --- | --- |
| `pocket-loader-a.bin`, `pocket-loader-b.bin` | the flash loader (1.0) M-Pad-Flasher runs on the BR25 of the SMC-PAD Pocket and Starrypad Mini, for RAM `0x20000` and `0x24000` | `loader/` with `tools/build_loader.sh` |
