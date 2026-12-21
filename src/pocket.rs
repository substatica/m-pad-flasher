//! The flash of the M-VAVE SMC-PAD Pocket and Donner Starrypad Mini (JieLi
//! BR25, 512 KiB): what is installed, and the map.
//!
//! The format is the AC791N's (formats.rs): sector 0 holds the flash header and
//! the boot table (uboot.boot, isd_config.ini, app_dir_head, key_mac), ENC with
//! key 0xFFFF; app_dir_head says where the app area is (0x1000). An app area's
//! file table and files are ENC per 32-byte block with the chip key XOR (the
//! block's offset from app_dir_head >> 2), so an app area further up (Pocket Pad
//! FM-1's, at 0x9000, which the open bootloader starts) is keyed from 0x1000 too.
//!
//! ```text
//! factory                          Pocket Pad FM-1 (open-smc-pad-pocket's layout)
//! 0x00000  sector 0                0x00000  sector 0 (unchanged)
//! 0x01000  factory firmware        0x01000  the open bootloader
//! 0x25000  its settings (VM)       0x09000  Pocket Pad FM-1
//!                                  0x71000  its settings (VM)
//! 0x75000.. the pad's own data: Bluetooth (BTIF), EXIF, USRFLASH, calibration
//!           (USRTRIM, 0x7E000), key_mac (0x7F000) -- never another pad's.
//!           (Pocket Pad FM-1 has its own BTIF, EXIF, USRFLASH here too: only
//!           the calibration tells the pads apart.)
//! ```

use crate::boards::BootKind;
use crate::formats::{AppStatus, Entry, SECTOR, boot_table, crc16, enc};
use crate::sectormap::Region;

pub const FLASH_SIZE: usize = 0x8_0000;
/// The pad's own data, written only from a backup of this very pad.
pub const FACTORY: (usize, usize) = (0x7_5000, FLASH_SIZE);
/// What says which pad a backup is from: the calibration (USRTRIM, each pad's
/// own) and key_mac. The rest of FACTORY is no proof: Pocket Pad FM-1 keeps
/// its own BTIF, EXIF and USRFLASH at 0x75000-0x7DFFF.
pub const IDENTITY: (usize, usize) = (0x7_E000, FLASH_SIZE);
/// Where the open bootloader (open-smc-pad-pocket) keeps the firmware it starts.
const OPEN_APP: usize = 0x9000;

/// n plain bytes at offset `off` of the app area at `base`, keyed from `head`.
pub fn app_read(flash: &[u8], head: usize, base: usize, off: usize, n: usize, key: u16) -> Vec<u8> {
    let rel = base.wrapping_sub(head);
    let mut out = Vec::with_capacity(n + 64);
    let mut a = off - off % 32;
    while a < off + n {
        let start = base + a;
        if start + 32 > flash.len() {
            break;
        }
        out.extend(enc(&flash[start..start + 32], key ^ ((rel.wrapping_add(a) >> 2) as u16)));
        a += 32;
    }
    out.into_iter().skip(off % 32).take(n).collect()
}

/// The file table of the app area at `base`.
pub fn app_table(flash: &[u8], head: usize, base: usize, key: u16) -> Vec<Entry> {
    let mut out = vec![];
    for i in 0..16 {
        let raw = app_read(flash, head, base, 32 * i, 32, key);
        if raw.len() < 32 {
            break;
        }
        let e = Entry::parse(&raw);
        if !e.valid {
            break;
        }
        out.push(e);
    }
    out
}

/// The app area's address, from the boot table.
pub fn app_head(flash: &[u8]) -> Option<usize> {
    boot_table(flash).iter().find(|e| e.name == "app_dir_head").map(|e| e.addr as usize).filter(|&a| a < flash.len())
}

/// A file of an app area, decrypted, with whether its CRC holds.
fn file(flash: &[u8], head: usize, base: usize, e: &Entry, key: u16) -> Option<(Vec<u8>, bool)> {
    let end = base.checked_add(e.addr as usize)?.checked_add(e.len as usize)?;
    if end > flash.len() {
        return None;
    }
    let data = app_read(flash, head, base, e.addr as usize, e.len as usize, key);
    let ok = crc16(&data) == e.data_crc;
    Some((data, ok))
}

/// The files (attribute 0x82) of an app area: their status, as formats.rs's.
fn status(flash: &[u8], head: usize, base: usize, table: &[Entry], key: u16) -> AppStatus {
    let files: Vec<&Entry> = table.iter().filter(|e| e.attr == 0x82).collect();
    if files.is_empty() {
        return AppStatus::NotFound;
    }
    for e in files {
        match file(flash, head, base, e, key) {
            Some((_, true)) => {}
            Some(_) => {
                let (start, end) = (base + e.addr as usize, base + e.addr as usize + e.len as usize);
                let mut s = start - start % SECTOR;
                while s < end {
                    if flash[s..s + SECTOR].iter().all(|&b| b == 0xFF) {
                        return AppStatus::Incomplete;
                    }
                    s += SECTOR;
                }
                return AppStatus::BadCrc;
            }
            None => return AppStatus::BadCrc,
        }
    }
    AppStatus::Ok
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// The NUL-terminated text at `at`.
fn text_at(b: &[u8], at: usize) -> String {
    let end = b[at..].iter().position(|&c| c == 0 || !(0x20..0x7F).contains(&c)).map_or(b.len(), |e| at + e);
    String::from_utf8_lossy(&b[at..end]).trim().to_string()
}

/// The first "x.y.z" standing on its own (NUL before and after) in a file.
fn version(b: &[u8]) -> Option<String> {
    for i in 1..b.len().saturating_sub(6) {
        if b[i - 1] != 0 || !b[i].is_ascii_digit() {
            continue;
        }
        let end = b[i..].iter().position(|&c| c == 0).map(|e| i + e)?;
        let s = &b[i..end];
        let parts: Vec<&[u8]> = s.split(|&c| c == b'.').collect();
        if s.len() <= 12 && parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.iter().all(u8::is_ascii_digit)) {
            return Some(String::from_utf8_lossy(s).into_owned());
        }
    }
    None
}

/// What a Pocket's flash holds.
pub struct Installed {
    pub bootloader: BootKind,
    pub bootloader_text: String,
    pub firmware_text: String,
    pub app_status: AppStatus,
    /// The firmware's file table (its regions: VM, BTIF, ...), and its area.
    pub table: Vec<Entry>,
    pub base: usize,
    /// "SMC-PAD Pocket" or "Starrypad Mini", when the factory firmware says.
    pub factory_model: Option<&'static str>,
}

pub fn installed(flash: &[u8], key: u16) -> Installed {
    let mut out = Installed {
        bootloader: BootKind::Damaged,
        bootloader_text: "damaged or missing (sector 0)".into(),
        firmware_text: "none".into(),
        app_status: AppStatus::NotFound,
        table: vec![],
        base: 0,
        factory_model: None,
    };
    let Some(head) = app_head(flash) else { return out };
    let table = app_table(flash, head, head, key);
    let first = table.iter().find(|e| e.name == "app.bin").and_then(|e| file(flash, head, head, e, key));
    out.bootloader = BootKind::Unknown;
    out.bootloader_text = "unreadable".into();
    out.firmware_text = "unknown".into();
    out.app_status = status(flash, head, head, &table, key);
    out.base = head;
    let Some((app, _)) = first else {
        out.firmware_text = "none".into();
        out.table = table;
        return out;
    };
    if find(&app, b"SMC-PAD bootloader").is_some() {
        // open-smc-pad-pocket's bootloader, which starts the firmware at 0x9000
        out.bootloader = BootKind::Open;
        out.bootloader_text = "open SMC-PAD bootloader (open-smc-pad-pocket)".into();
        let fw = app_table(flash, head, OPEN_APP, key);
        out.app_status = status(flash, head, OPEN_APP, &fw, key);
        out.firmware_text = match fw.iter().find(|e| e.name == "app.bin").and_then(|e| file(flash, head, OPEN_APP, e, key)) {
            Some((t, _)) if find(&t, b"Pocket Pad FM-1").is_some() => {
                format!("Pocket Pad FM-1 {}", version(&t).unwrap_or_else(|| "(version unknown)".into()))
            }
            Some((t, _)) if find(&t, b"SMC-PAD Pocket").is_some() => "open SMC-PAD Pocket firmware".into(),
            Some(_) => "unknown".into(),
            None => "none".into(),
        };
        out.table = fw;
        out.base = OPEN_APP;
        return out;
    }
    // no bootloader of its own: the factory firmware is the app area at app_dir_head
    out.bootloader = BootKind::Stock;
    out.bootloader_text = "none: the firmware starts directly (factory)".into();
    for (tag, model) in [(&b"SMC-PAD Pocket_"[..], "SMC-PAD Pocket"), (&b"STARRYPAD MINI_"[..], "Starrypad Mini")] {
        if let Some(at) = find(&app, tag) {
            out.firmware_text = format!("{} (factory)", text_at(&app, at));
            out.factory_model = Some(model);
        }
    }
    out.table = table;
    out
}

/// The 128 sectors, labelled.
pub fn sector_map(flash: &[u8], key: u16) -> Vec<Region> {
    let n = flash.len() / SECTOR;
    let mut out = vec![Region::Free; n];
    let mut mark = |r: Region, start: usize, end: usize| {
        for s in start / SECTOR..end.div_ceil(SECTOR).min(n) {
            out[s] = r;
        }
    };
    let i = installed(flash, key);
    let head = app_head(flash).unwrap_or(0x1000);
    if i.bootloader == BootKind::Open {
        mark(Region::Boot, head, OPEN_APP);
    }
    let files: Vec<&Entry> = i.table.iter().filter(|e| e.attr == 0x82).collect();
    if !files.is_empty() {
        let end = i.base + files.iter().map(|e| e.addr as usize + e.len as usize).max().unwrap_or(0);
        mark(Region::Firmware, i.base, end);
        for e in i.table.iter().filter(|e| e.attr == 0x12 || e.attr == 0x92) {
            if let Some(r) = crate::sectormap::region_of(&e.name) {
                let end = (e.addr as usize).saturating_add(e.len as usize);
                // a VM entry covers the free flash after the settings too: only its first sector holds them
                let end = if r == Region::Settings { end.min(e.addr as usize + SECTOR) } else { end };
                if e.len > 0 && end <= flash.len() {
                    mark(r, e.addr as usize, end);
                }
            }
        }
    }
    mark(Region::Boot, 0, SECTOR);
    if let Some(k) = boot_table(flash).iter().find(|e| e.name == "key_mac") {
        mark(Region::Mac, k.addr as usize, (k.addr as usize).saturating_add(k.len as usize).min(flash.len()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_stands_on_its_own() {
        assert_eq!(version(b"\0x\0Pocket Pad FM-1 \x001.2.0\0zz"), Some("1.2.0".into()));
        assert_eq!(version(b"\0v1.2.0\0\x002.3\0\x0010.20.30\0"), Some("10.20.30".into()));
        assert_eq!(version(b"\0abc\0"), None);
    }
}

