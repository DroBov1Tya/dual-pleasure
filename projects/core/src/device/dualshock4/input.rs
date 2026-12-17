use dp_protocol::controller::{Battery, ChargeState};
use dp_protocol::input::{Buttons, InputState, Motion, Stick, TouchPoint};

use crate::device::Frame;

const USB_INPUT: u8 = 0x01;
const BT_INPUT: u8 = 0x11;

/// Parses one input report, from USB or Bluetooth. Anything else gives `None`.
pub fn parse(report: &[u8]) -> Option<Frame> {
    let payload = match *report.first()? {
        USB_INPUT if report.len() >= 64 => &report[1..],
        BT_INPUT if report.len() >= 78 => &report[3..],
        _ => return None,
    };
    Some(parse_payload(payload))
}

fn parse_payload(p: &[u8]) -> Frame {
    let (b0, b1, b2) = (p[4], p[5], p[6]);
    let mut buttons = Buttons::empty();
    buttons.set_hat(b0 & 0x0F);
    buttons.set(Buttons::WEST, b0 & 0x10 != 0);
    buttons.set(Buttons::SOUTH, b0 & 0x20 != 0);
    buttons.set(Buttons::EAST, b0 & 0x40 != 0);
    buttons.set(Buttons::NORTH, b0 & 0x80 != 0);
    buttons.set(Buttons::L1, b1 & 0x01 != 0);
    buttons.set(Buttons::R1, b1 & 0x02 != 0);
    buttons.set(Buttons::L2, b1 & 0x04 != 0);
    buttons.set(Buttons::R2, b1 & 0x08 != 0);
    buttons.set(Buttons::SELECT, b1 & 0x10 != 0);
    buttons.set(Buttons::START, b1 & 0x20 != 0);
    buttons.set(Buttons::L3, b1 & 0x40 != 0);
    buttons.set(Buttons::R3, b1 & 0x80 != 0);
    buttons.set(Buttons::HOME, b2 & 0x01 != 0);
    buttons.set(Buttons::TOUCHPAD, b2 & 0x02 != 0);

    let i16_at = |i: usize| i16::from_le_bytes([p[i], p[i + 1]]);
    let input = InputState {
        left_stick: Stick { x: p[0], y: p[1] },
        right_stick: Stick { x: p[2], y: p[3] },
        left_trigger: p[7],
        right_trigger: p[8],
        buttons,
        touch: [touch(&p[34..38]), touch(&p[38..42])],
        motion: Motion {
            gyro: [i16_at(12), i16_at(14), i16_at(16)],
            accel: [i16_at(18), i16_at(20), i16_at(22)],
        },
    };
    Frame { input, battery: Some(battery(p[29])) }
}

fn touch(b: &[u8]) -> TouchPoint {
    TouchPoint {
        active: b[0] & 0x80 == 0,
        x: b[1] as u16 | ((b[2] as u16 & 0x0F) << 8),
        y: (b[2] as u16 >> 4) | ((b[3] as u16) << 4),
    }
}

fn battery(status: u8) -> Battery {
    let level = status & 0x0F;
    let cable = status & 0x10 != 0;
    match (cable, level) {
        (true, 11..) => Battery { percent: 100, charge: ChargeState::Full },
        (true, l) => Battery { percent: (l * 10 + 5).min(100), charge: ChargeState::Charging },
        (false, l) => Battery { percent: (l * 10 + 5).min(100), charge: ChargeState::Discharging },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usb_and_bluetooth_agree() {
        let mut usb = [0u8; 64];
        usb[0] = USB_INPUT;
        usb[1..5].copy_from_slice(&[10, 20, 128, 128]);
        usb[5] = 0x08 | 0x80; // hat centred, triangle
        usb[7] = 0x01; // PS
        usb[30] = 0x1B; // cable, full
        usb[35] = 0x80;
        usb[39] = 0x80;
        let mut bt = [0u8; 78];
        bt[0] = BT_INPUT;
        bt[3..66].copy_from_slice(&usb[1..64]);

        let f = parse(&usb).unwrap();
        assert_eq!(parse(&bt), Some(f));
        assert_eq!(f.input.left_stick, Stick { x: 10, y: 20 });
        assert!(f.input.buttons.contains(Buttons::NORTH | Buttons::HOME));
        assert!(!f.input.buttons.contains(Buttons::DPAD_UP));
        assert_eq!(f.battery, Some(Battery { percent: 100, charge: ChargeState::Full }));
        assert!(!f.input.touch[0].active);
    }
}
