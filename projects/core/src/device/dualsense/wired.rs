//! Translating between a pad on Bluetooth and the wired pad games are shown: input reports
//! become USB reports, and what a game writes to the wired pad becomes Bluetooth reports.

pub const USB_INPUT_LEN: usize = 64;
const USB_INPUT: u8 = 0x01;
const BT_INPUT: u8 = 0x31;
const USB_OUTPUT: u8 = 0x02;
/// The common part of an output report, the same over both links.
pub const COMMON_LEN: usize = 47;

/// A Bluetooth input report as the USB pad would send it: the same 63 bytes after the id.
pub fn usb_input_from_bluetooth(report: &[u8]) -> Option<[u8; USB_INPUT_LEN]> {
    if report.first() != Some(&BT_INPUT) || report.len() < 2 + USB_INPUT_LEN - 1 {
        return None;
    }
    let mut out = [0u8; USB_INPUT_LEN];
    out[0] = USB_INPUT;
    out[1..].copy_from_slice(&report[2..2 + USB_INPUT_LEN - 1]);
    Some(out)
}

/// The common part of a USB output report a game wrote, if it is one.
pub fn common_from_usb_output(report: &[u8]) -> Option<[u8; COMMON_LEN]> {
    if report.first() != Some(&USB_OUTPUT) || report.len() < 1 + COMMON_LEN {
        return None;
    }
    let mut common = [0u8; COMMON_LEN];
    common.copy_from_slice(&report[1..1 + COMMON_LEN]);
    Some(common)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bluetooth_input_becomes_usb_input() {
        let mut bt = [0u8; 78];
        bt[0] = BT_INPUT;
        bt[1] = 0xAA; // Bluetooth-only header byte
        bt[2] = 0x11; // left stick x
        bt[64] = 0x77; // last byte the USB report carries
        let usb = usb_input_from_bluetooth(&bt).unwrap();
        assert_eq!((usb[0], usb[1], usb[63]), (USB_INPUT, 0x11, 0x77));
        assert!(usb_input_from_bluetooth(&[0x01; 64]).is_none());
    }

    #[test]
    fn usb_output_gives_its_common_part() {
        let mut out = [0u8; 48];
        out[0] = USB_OUTPUT;
        out[1] = 0x0F;
        out[47] = 0x99;
        let common = common_from_usb_output(&out).unwrap();
        assert_eq!((common[0], common[46]), (0x0F, 0x99));
        assert!(common_from_usb_output(&[0x05; 48]).is_none());
    }
}
