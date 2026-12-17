//! The DualShock 4: input reports and output reports, over USB, its wireless adapter or
//! Bluetooth.

mod input;
mod output;

use dp_protocol::controller::Transport;
use hidapi::HidDevice;

pub use input::parse;
pub use output::Output;

/// USB feature report that carries the pad's Bluetooth address.
const FEATURE_MAC_USB: u8 = 0x12;
/// Feature reports whose read switches a Bluetooth pad to full reports.
const FEATURE_CALIBRATION_BT: u8 = 0x05;
const FEATURE_CALIBRATION_LEGACY: u8 = 0x02;

/// Gets the pad ready to talk. Returns whether it answered (a paired pad that is switched
/// off stays listed over Bluetooth but answers nothing) and its Bluetooth address.
pub fn prepare(device: &HidDevice, transport: Transport, serial: Option<&str>) -> (bool, Option<[u8; 6]>) {
    match transport {
        Transport::Bluetooth => {
            let mut buf = [0u8; 41];
            buf[0] = FEATURE_CALIBRATION_BT;
            let mut answered = device.get_feature_report(&mut buf).is_ok();
            if !answered {
                let mut legacy = [0u8; 37];
                legacy[0] = FEATURE_CALIBRATION_LEGACY;
                answered = device.get_feature_report(&mut legacy).is_ok();
            }
            (answered, serial.and_then(parse_mac))
        }
        _ => {
            let mut buf = [0u8; 16];
            buf[0] = FEATURE_MAC_USB;
            match device.get_feature_report(&mut buf) {
                Ok(n) if n >= 7 => {
                    let mut mac = [0u8; 6];
                    for (i, byte) in mac.iter_mut().enumerate() {
                        *byte = buf[6 - i];
                    }
                    (true, (mac != [0; 6]).then_some(mac))
                }
                _ => (true, serial.and_then(parse_mac)),
            }
        }
    }
}

/// Reads `a0:5a:5e:01:02:03` or `a05a5e010203`.
fn parse_mac(text: &str) -> Option<[u8; 6]> {
    let hex: String = text.chars().filter(char::is_ascii_hexdigit).collect();
    if hex.len() != 12 {
        return None;
    }
    let mut mac = [0u8; 6];
    for (i, byte) in mac.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(mac)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_forms() {
        assert_eq!(parse_mac("a0:5a:5e:01:02:03"), Some([0xa0, 0x5a, 0x5e, 1, 2, 3]));
        assert_eq!(parse_mac("A05A5E010203"), Some([0xa0, 0x5a, 0x5e, 1, 2, 3]));
        assert_eq!(parse_mac("nope"), None);
    }
}
