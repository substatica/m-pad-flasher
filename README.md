# M-Pad-Flasher

<p>
  <a href="../../releases/latest"><img src="docs/download-button.svg" alt="Download M-Pad-Flasher" width="320" height="64"></a>
</p>

**Free for Windows, macOS and Linux.** A fork of
[M-Flasher](https://github.com/jvitkauskas/m-flasher) by Julius Vitkauskas that
adds the **M-VAVE SMC-PAD Pocket** and its twin, the **Donner Starrypad Mini**.
M-Pad-Flasher 1.0.0 is M-Flasher 0.13.0 with the pads added.

Back up, restore and reinstall the firmware of an **M-VAVE FM-1** (or its
rebranded twin, the **Fame MiniFM**) or **SMK-37 Pro / Elite** over USB, and
install
[m-bootloader](https://github.com/jvitkauskas/m-bootloader). Back up and
restore the whole flash of an **SMC-PAD Pocket** or **Starrypad Mini**: a way
back to the pad's factory firmware from its backup. It talks to the chip's
built-in USB download mode.

> Unofficial: not affiliated with M-VAVE, Donner or JieLi. It saves a backup
> before it writes anything and checks every write, but use it at your own
> risk.

![M-Flasher's window connected to an FM-1 in download mode, with m-bootloader installed: the device panel, the operations and the flash map](docs/screenshot.jpg)

## What it does

- **Back up** the whole flash, and **restore** a backup.
- **Install firmware** from M-VAVE's `.fwsc` packages, as downloaded (FM-1,
  SMK-37).
- **Install m-bootloader**, or put the stock one back (FM-1, SMK-37).
- A **flash map** shows what each part of the flash holds and, before a
  write, exactly what will change.
- Checks the package or backup is for this model, writes only what changes,
  and verifies everything written: see [Safety](docs/safety.md).
- A command line as well as the window.

## SMC-PAD Pocket and Starrypad Mini

The pads have a different chip (JieLi BR25, 512 KiB of flash) and no
firmware packages. M-Pad-Flasher backs up and restores their whole flash:

- **Download mode:** with [Pocket Pad FM-1](https://github.com/substatica/pocket-pad-fm1)
  on the pad (a build with download mode), connect it: M-Pad-Flasher finds it
  on USB MIDI and **DOWNLOAD MODE** switches it over. The pad stays in
  download mode for two minutes, then starts its firmware again. The factory
  firmware has no USB connection to the computer and no download mode of its
  own: install Pocket Pad FM-1 from its
  [install page](https://substatica.github.io/pocket-pad-fm1/) first, and
  save the backup it offers.
- **Backup** reads all 128 sectors, checked by the chip's CRC32.
- **Restore** of this pad's own backup writes everything back, the factory
  firmware included. A backup of another pad leaves this pad's own data
  (0x75000 up: calibration, Bluetooth) as it is. The pads are told apart by
  their calibration. The install page's backup ZIP can be restored as it is
  (its `raw.bin`, checked against the SHA-256 saved with it).
- **Firmware** is not installed here: Pocket Pad FM-1 installs and updates
  itself over MIDI, from its install page.

The flash loader M-Pad-Flasher runs on the pad (`data/pocket-loader-*.bin`) is
built from [pocket-pad-fm1](https://github.com/substatica/pocket-pad-fm1)'s
`loader/` (MIT).

## Getting started

1. Download M-Pad-Flasher from the [releases](../../releases). Its builds are
   not signed, so the first start needs one extra confirmation.
2. Put the unit in **download mode** and connect it with a USB data cable:
   - with the unit running normally (M-VAVE's firmware, Felucca or Pocket Pad
     FM-1), just connect it: M-Pad-Flasher finds it on USB MIDI and its
     **DOWNLOAD MODE** button switches it over. Another firmware that knows
     the same message but names its port differently: **CHOOSE ITS MIDI PORT**;
   - with m-bootloader: hold **REC** (SMK-37: **SEQ REC**) while
     switching it on;
   - with Felucca, SLOOP or Snoop37 running: hold **OCT-** and **OCT+** for 5 s.
3. M-Pad-Flasher finds the unit and shows what is on it. Start with a backup.

An FM-1 or SMK-37 with the stock bootloader and stock firmware cannot enter
download mode from its keys, but **DOWNLOAD MODE** works on it. Installing
[m-bootloader](https://github.com/jvitkauskas/m-bootloader) adds the keys and
a recovery menu for when the firmware does not start.

## More

- [Using M-Pad-Flasher](docs/usage.md): each system, download mode, the
  actions, the command line
- [Safety](docs/safety.md): what is checked before and after every write
- [How it works](docs/development.md): the protocol, the source, building

## Support

M-Pad-Flasher is free. Most of it is M-Flasher: support its author,
Julius Vitkauskas:
[Sponsor on GitHub](https://github.com/sponsors/jvitkauskas) ·
[Donate on Ko-fi](https://ko-fi.com/jvitkauskas)

Privacy: this program has no network code. It talks to the unit over USB.

## Credits and license

MIT ([LICENSE](LICENSE)). M-Flasher by
[Julius Vitkauskas](https://github.com/jvitkauskas); SMC-PAD Pocket support by
substatica. Bundled files and their licenses:
[data/NOTICE.md](data/NOTICE.md) and
[assets/README.md](assets/README.md). The protocol follows
[jl-uboot-tool](https://github.com/kagaimiq/jl-uboot-tool) by kagaimiq, and the
safety rules those of
[MvaveFM1Unbricker](https://github.com/Quixotic7/MvaveFM1Unbricker) and
[FM-1 Transporter](https://github.com/kurogedelic/FM-1-transporter). The
Pocket loader uses the flash driver of
[open-smc-pad-pocket](https://github.com/DRCRecoveryData/open-smc-pad-pocket)
(MIT).
