//! The virtual DualShock 4: full 64-byte input reports (gyro and touchpad included),
//! canned feature reports, and the game's rumble and light bar colour.

mod descriptors;

use dp_protocol::feedback::{Color, Rumble};
use tokio::sync::watch;

use super::gadget::{Control, Gadget, Setup};
use super::protocol::DeviceInfo;
use crate::emulation::GameFeedback;

/// The Bluetooth address the virtual pad reports: locally administered, starting
/// 02:44:50 ("DP"), so the app knows its own pad and never mirrors it again.
pub const OWN_MAC: [u8; 6] = [0x02, 0x44, 0x50, 0x00, 0x00, 0x01];

/// Calibration that makes gyro and accelerometer readings pass through unscaled:
/// no bias, ±8192 ranges, 540°/s speed.
const CALIBRATION: [u8; 37] = [
    0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x20, 0x00, 0xE0, 0x00, 0x20, 0x00, 0xE0, 0x00, 0x20, 0x00, 0xE0,
    0x1C, 0x02, 0x1C, 0x02, 0x00, 0x20, 0x00, 0xE0, 0x00, 0x20, 0x00, 0xE0, 0x00, 0x20, 0x00, 0xE0, 0x00, 0x00,
];

/// Firmware information, as a real pad answers it.
const FIRMWARE: [u8; 49] = [
    0xA3, 0x41, 0x75, 0x67, 0x20, 0x20, 0x33, 0x20, 0x32, 0x30, 0x31, 0x33, 0x00, 0x00, 0x00, 0x00, 0x00, 0x30, 0x37, 0x3A,
    0x30, 0x31, 0x3A, 0x31, 0x32, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x31, 0x03, 0x00, 0x00,
    0x00, 0x49, 0x00, 0x05, 0x00, 0x00, 0x80, 0x03, 0x00,
];

pub struct VirtualDualShock4 {
    feedback: watch::Sender<GameFeedback>,
}

impl VirtualDualShock4 {
    pub fn new(feedback: watch::Sender<GameFeedback>) -> Self {
        Self { feedback }
    }
}

/// The report of a pad at rest.
pub fn idle_report() -> Vec<u8> {
    let mut r = vec![0u8; 64];
    r[0] = 0x01;
    r[1..5].fill(0x80);
    r[5] = 0x08;
    r
}

/// Pairing information: our own address (reversed) then a host address.
fn pairing() -> Vec<u8> {
    let mut r = vec![0u8; 16];
    r[0] = 0x12;
    for (i, b) in OWN_MAC.iter().rev().enumerate() {
        r[1 + i] = *b;
    }
    r[7..10].copy_from_slice(&[0x08, 0x25, 0x00]);
    r
}

/// Output report 0x05: rumble (small at 4, large at 5) and light bar (6..=8).
fn hear(feedback: &watch::Sender<GameFeedback>, data: &[u8]) {
    if data.first() != Some(&0x05) || data.len() < 9 {
        return;
    }
    let flags = data[1];
    feedback.send_modify(|f| {
        if flags & 0x01 != 0 {
            f.rumble = Rumble { large: data[5], small: data[4] };
        }
        if flags & 0x02 != 0 {
            f.light = Some(Color::new(data[6], data[7], data[8]));
        }
    });
}

impl Gadget for VirtualDualShock4 {
    fn info(&self) -> DeviceInfo {
        DeviceInfo {
            path: "/sys/devices/dual-pleasure/usb1/1-1".into(),
            busid: super::BUSID.into(),
            busnum: 1,
            devnum: 1,
            speed: 2,
            vendor: descriptors::VENDOR,
            product: descriptors::PRODUCT,
            bcd_device: descriptors::BCD_DEVICE,
            class: 0,
            subclass: 0,
            protocol: 0,
            configuration_value: 1,
            num_configurations: 1,
            interfaces: vec![(3, 0, 0)],
        }
    }

    fn control(&mut self, s: Setup, data: &[u8]) -> Control {
        let (report_type, id) = ((s.value >> 8) as u8, s.value as u8);
        match (s.kind(), s.request) {
            (0, 0x06) => match (s.value >> 8) as u8 {
                0x01 => Control::Data(descriptors::DEVICE.to_vec()),
                0x02 => Control::Data(descriptors::CONFIGURATION.to_vec()),
                0x03 => descriptors::string(s.value as u8).map(Control::Data).unwrap_or(Control::Stall),
                0x21 => Control::Data(descriptors::hid().to_vec()),
                0x22 => Control::Data(descriptors::HID_REPORT.to_vec()),
                _ => Control::Stall,
            },
            (0, 0x00) => Control::Data(vec![0, 0]),
            (0, 0x08) => Control::Data(vec![1]),
            (0, 0x0A) => Control::Data(vec![0]),
            (0, 0x01 | 0x03 | 0x09 | 0x0B) => Control::Data(vec![]),
            // HID GET_REPORT for feature reports.
            (1, 0x01) if report_type == 3 => match id {
                0x02 => Control::Data(CALIBRATION.to_vec()),
                0x12 => Control::Data(pairing()),
                0xA3 => Control::Data(FIRMWARE.to_vec()),
                _ => Control::Stall,
            },
            // HID SET_REPORT: an output report is the game's feedback; feature writes are taken.
            (1, 0x09) => {
                if report_type == 2 {
                    hear(&self.feedback, data);
                }
                Control::Data(vec![])
            }
            (1, 0x0A | 0x0B) => Control::Data(vec![]),
            (1, 0x02) => Control::Data(vec![0]),
            (1, 0x03) => Control::Data(vec![1]),
            _ => Control::Stall,
        }
    }

    fn data_out(&mut self, endpoint: u8, data: &[u8]) {
        if endpoint == descriptors::ENDPOINT_OUT {
            hear(&self.feedback, data);
        }
    }

    fn iso_out(&mut self, _endpoint: u8, _packets: &[&[u8]]) {}

    fn input_endpoint(&self) -> u8 {
        descriptors::ENDPOINT_IN & 0x0F
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rumble_and_light_from_output_report() {
        let (tx, rx) = watch::channel(GameFeedback::default());
        let mut report = [0u8; 32];
        report[..9].copy_from_slice(&[0x05, 0x03, 0, 0, 40, 200, 1, 2, 3]);
        hear(&tx, &report);
        let f = *rx.borrow();
        assert_eq!(f.rumble, Rumble { large: 200, small: 40 });
        assert_eq!(f.light, Some(Color::new(1, 2, 3)));
    }

    #[test]
    fn feature_reports() {
        let (tx, _rx) = watch::channel(GameFeedback::default());
        let mut pad = VirtualDualShock4::new(tx);
        let get = |id: u16| Setup { request_type: 0xA1, request: 0x01, value: 0x0300 | id, index: 0, length: 64 };
        assert!(matches!(pad.control(get(0x02), &[]), Control::Data(d) if d.len() == 37));
        let Control::Data(p) = pad.control(get(0x12), &[]) else { panic!() };
        assert_eq!(&p[1..7], &[0x01, 0x00, 0x00, 0x50, 0x44, 0x02], "our address, reversed");
        assert!(matches!(pad.control(get(0x81), &[]), Control::Stall));
    }
}
