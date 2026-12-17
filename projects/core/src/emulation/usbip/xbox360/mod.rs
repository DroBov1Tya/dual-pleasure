//! The virtual Xbox 360 pad: answers enumeration like the real controller, sends 20-byte
//! input reports, and hears rumble and the player LED from Windows and games.

mod descriptors;

use dp_protocol::feedback::Rumble;
use tokio::sync::watch;

use super::gadget::{Control, Gadget, Setup};
use super::protocol::DeviceInfo;
use crate::emulation::GameFeedback;
use crate::emulation::mapping::xbox::XGamepad;

pub struct VirtualXbox360 {
    feedback: watch::Sender<GameFeedback>,
}

impl VirtualXbox360 {
    pub fn new(feedback: watch::Sender<GameFeedback>) -> Self {
        Self { feedback }
    }
}

/// The report of a pad at rest.
pub fn idle_report() -> Vec<u8> {
    XGamepad::default().to_report().to_vec()
}

/// Rumble `[00 08 00 large small ..]` or player LED `[01 03 pattern]` from the host.
fn hear(feedback: &watch::Sender<GameFeedback>, data: &[u8]) {
    match data {
        [0x00, 0x08, _, large, small, ..] => {
            feedback.send_modify(|f| f.rumble = Rumble { large: *large, small: *small });
        }
        [0x01, 0x03, pattern, ..] => {
            // 2..=5 flash then stay on for players 1..=4; 6..=9 stay on.
            let player = match pattern {
                0x02..=0x05 => Some((*pattern - 0x02) as u32),
                0x06..=0x09 => Some((*pattern - 0x06) as u32),
                _ => None,
            };
            if player.is_some() {
                feedback.send_modify(|f| f.player = player);
            }
        }
        _ => {}
    }
}

impl Gadget for VirtualXbox360 {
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
            class: 0xFF,
            subclass: 0xFF,
            protocol: 0xFF,
            configuration_value: 1,
            num_configurations: 1,
            interfaces: vec![(0xFF, 0x5D, 0x01), (0xFF, 0x5D, 0x03), (0xFF, 0x5D, 0x02), (0xFF, 0xFD, 0x13)],
        }
    }

    fn control(&mut self, s: Setup, _data: &[u8]) -> Control {
        const VENDOR: u8 = 2;
        match (s.kind(), s.request) {
            (0, 0x06) => match (s.value >> 8) as u8 {
                0x01 => Control::Data(descriptors::DEVICE.to_vec()),
                0x02 => Control::Data(descriptors::CONFIGURATION.to_vec()),
                0x03 => descriptors::string(s.value as u8).map(Control::Data).unwrap_or(Control::Stall),
                _ => Control::Stall,
            },
            (0, 0x00) => Control::Data(vec![0, 0]),
            (0, 0x08) => Control::Data(vec![1]),
            (0, 0x0A) => Control::Data(vec![0]),
            (0, 0x01 | 0x03 | 0x09 | 0x0B) => Control::Data(vec![]),
            // The serial number xusb22 reads; capability requests must fail, as on the
            // drivers that work; security requests only come from a console.
            (VENDOR, 0x01) if s.request_type == 0xC0 && s.length == 4 => Control::Data(vec![0x31, 0x3F, 0xCF, 0xDC]),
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
    fn rumble_and_player_led() {
        let (tx, rx) = watch::channel(GameFeedback::default());
        hear(&tx, &[0x00, 0x08, 0x00, 200, 50, 0, 0, 0]);
        hear(&tx, &[0x01, 0x03, 0x03]);
        let f = *rx.borrow();
        assert_eq!(f.rumble, Rumble { large: 200, small: 50 });
        assert_eq!(f.player, Some(1));
        hear(&tx, &[0x01, 0x03, 0x0A]);
        assert_eq!(rx.borrow().player, Some(1), "animations keep the slot");
    }

    #[test]
    fn serial_answers_and_capabilities_stall() {
        let (tx, _rx) = watch::channel(GameFeedback::default());
        let mut pad = VirtualXbox360::new(tx);
        let serial = Setup { request_type: 0xC0, request: 0x01, value: 0, index: 0, length: 4 };
        assert!(matches!(pad.control(serial, &[]), Control::Data(d) if d.len() == 4));
        let caps = Setup { request_type: 0xC1, request: 0x01, value: 0x0100, index: 0, length: 20 };
        assert!(matches!(pad.control(caps, &[]), Control::Stall));
    }
}
