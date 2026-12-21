//! The chips whose ROM download mode M-Pad-Flasher speaks: the AC791N of the
//! FM-1 and SMK-37 (M-Flasher's), and the BR25 (AC6966C) of the M-VAVE SMC-PAD
//! Pocket and the Donner Starrypad Mini. Both ROMs show up as a USB disk
//! ("UBOOT1.00") taking the same vendor commands (FB06 write RAM, FD07 read RAM,
//! FB08 jump, with the same scrambling); each needs its own flash loader.

/// JieLi's USB vendor ID, the same for both ROMs.
pub const USB_VID: u16 = 0x4C4A;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chip {
    /// JieLi AC791N (WL82): FM-1, Fame MiniFM, SMK-37 Pro / Elite. 1 MiB flash.
    Ac791n,
    /// JieLi AC6966C (BR25): SMC-PAD Pocket, Starrypad Mini. 512 KiB flash.
    Br25,
}

pub const CHIPS: [Chip; 2] = [Chip::Ac791n, Chip::Br25];

/// The ROM's SCSI product, the same for both.
pub const PRODUCT: &str = "UBOOT1.00";

impl Chip {
    /// The ROM's SCSI vendor.
    pub fn vendor(self) -> &'static str {
        match self {
            Chip::Ac791n => "WL82",
            Chip::Br25 => "BR25",
        }
    }

    pub fn usb_pid(self) -> u16 {
        match self {
            Chip::Ac791n => 0x8057,
            Chip::Br25 => 0x2542,
        }
    }

    pub fn flash_size(self) -> usize {
        match self {
            Chip::Ac791n => 0x10_0000,
            Chip::Br25 => 0x8_0000,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Chip::Ac791n => "AC791N",
            Chip::Br25 => "BR25",
        }
    }

    /// The chip whose download mode answers INQUIRY with this vendor and product.
    pub fn from_inquiry(vendor: &str, product: &str) -> Option<Chip> {
        CHIPS.into_iter().find(|c| c.vendor() == vendor && product == PRODUCT)
    }

    /// The chip whose download mode has this USB product ID (vendor USB_VID).
    pub fn from_usb(vid: u16, pid: u16) -> Option<Chip> {
        (vid == USB_VID).then(|| CHIPS.into_iter().find(|c| c.usb_pid() == pid)).flatten()
    }
}

/// "WL82 UBOOT1.00 or BR25 UBOOT1.00", for messages.
pub fn known_text() -> String {
    CHIPS.iter().map(|c| format!("{} {PRODUCT}", c.vendor())).collect::<Vec<_>>().join(" or ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_chip_is_found_by_its_names_and_ids() {
        for c in CHIPS {
            assert_eq!(Chip::from_inquiry(c.vendor(), PRODUCT), Some(c));
            assert_eq!(Chip::from_usb(USB_VID, c.usb_pid()), Some(c));
        }
        assert_eq!(Chip::from_inquiry("BR25", "UBOOT2.00"), None);
        assert_eq!(Chip::from_inquiry("BR23", PRODUCT), None);
        assert_eq!(Chip::from_usb(0x1234, 0x2542), None);
        assert_eq!(Chip::from_usb(USB_VID, 0x1234), None);
    }
}
