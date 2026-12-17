//! What differs between USB and Bluetooth: the checksum Bluetooth reports carry, and how a
//! device path names its link.

/// The CRC-32 a Sony pad expects at the end of a Bluetooth report: computed over a one-byte
/// HID header (0xA1 input, 0xA2 output, 0xA3 feature) followed by the report.
pub fn bluetooth_crc(header: u8, report: &[u8]) -> u32 {
    let mut hasher = crc32fast::Hasher::new();
    hasher.update(&[header]);
    hasher.update(report);
    hasher.finalize()
}

/// Seals a Bluetooth output report: the last four bytes become its checksum.
pub fn seal_bluetooth_output(report: &mut [u8]) {
    let len = report.len();
    let crc = bluetooth_crc(0xA2, &report[..len - 4]);
    report[len - 4..].copy_from_slice(&crc.to_le_bytes());
}

/// Windows names Bluetooth HID devices after the HID service class.
pub fn path_is_bluetooth(path: &str) -> bool {
    path.to_ascii_lowercase().contains("00001124-0000-1000-8000-00805f9b34fb")
}

/// Turns a Windows HID device path into the device instance id HidHide works with:
/// `\\?\hid#vid_054c&pid_0ce6#7&1a&0&0000#{4d1e…}` becomes `HID\VID_054C&PID_0CE6\7&1A&0&0000`.
pub fn instance_id_from_path(path: &str) -> String {
    let trimmed = path.trim_start_matches(r"\\?\").trim_start_matches(r"\\.\");
    let without_class = match trimmed.rfind("#{") {
        Some(i) => &trimmed[..i],
        None => trimmed,
    };
    without_class.replace('#', "\\").to_ascii_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instance_id_of_usb_path() {
        let path = r"\\?\hid#vid_054c&pid_0ce6&mi_03#7&2a3b4c5d&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}";
        assert_eq!(instance_id_from_path(path), r"HID\VID_054C&PID_0CE6&MI_03\7&2A3B4C5D&0&0000");
    }

    #[test]
    fn instance_id_of_bluetooth_path() {
        let path = r"\\?\hid#{00001124-0000-1000-8000-00805f9b34fb}_vid&0002054c_pid&0ce6#9&1ab&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}";
        assert_eq!(
            instance_id_from_path(path),
            r"HID\{00001124-0000-1000-8000-00805F9B34FB}_VID&0002054C_PID&0CE6\9&1AB&0&0000"
        );
        assert!(path_is_bluetooth(path));
    }

    #[test]
    fn sealed_report_verifies() {
        let mut report = [0u8; 78];
        report[0] = 0x31;
        seal_bluetooth_output(&mut report);
        let crc = u32::from_le_bytes(report[74..].try_into().unwrap());
        assert_eq!(crc, bluetooth_crc(0xA2, &report[..74]));
        assert_ne!(crc, 0);
    }
}
