use dp_protocol::controller::Transport;

use crate::device::{Command, link};

const USB_OUTPUT: u8 = 0x05;
const BT_OUTPUT: u8 = 0x11;
const USB_LEN: usize = 32;
const BT_LEN: usize = 78;

const RUMBLE: u8 = 0x01;
const LIGHTBAR: u8 = 0x02;
/// HID report with checksum, polling every 4 ms.
const BT_HW_CONTROL: u8 = 0xC4;

/// Builds output reports for one DualShock 4.
pub struct Output {
    transport: Transport,
}

impl Output {
    pub fn new(transport: Transport) -> Self {
        Self { transport }
    }

    pub fn encode(&mut self, cmd: &Command) -> Vec<u8> {
        let common = [
            RUMBLE | LIGHTBAR,
            0,
            0,
            cmd.rumble.small,
            cmd.rumble.large,
            cmd.light.r,
            cmd.light.g,
            cmd.light.b,
            0,
            0,
        ];
        match self.transport {
            Transport::Bluetooth => {
                let mut report = vec![0u8; BT_LEN];
                report[0] = BT_OUTPUT;
                report[1] = BT_HW_CONTROL;
                report[3..13].copy_from_slice(&common);
                link::seal_bluetooth_output(&mut report);
                report
            }
            _ => {
                let mut report = vec![0u8; USB_LEN];
                report[0] = USB_OUTPUT;
                report[1..11].copy_from_slice(&common);
                report
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use dp_protocol::feedback::{Color, Rumble};

    use super::*;

    #[test]
    fn usb_layout() {
        let cmd = Command {
            rumble: Rumble { large: 9, small: 8 },
            light: Color::new(1, 2, 3),
            ..Command::default()
        };
        let r = Output::new(Transport::Usb).encode(&cmd);
        assert_eq!(&r[..9], &[USB_OUTPUT, 0x03, 0, 0, 8, 9, 1, 2, 3]);
        assert_eq!(r.len(), USB_LEN);
    }

    #[test]
    fn bluetooth_is_sealed() {
        let r = Output::new(Transport::Bluetooth).encode(&Command::default());
        assert_eq!(r[0], BT_OUTPUT);
        let crc = u32::from_le_bytes(r[74..78].try_into().unwrap());
        assert_eq!(crc, link::bluetooth_crc(0xA2, &r[..74]));
    }
}
