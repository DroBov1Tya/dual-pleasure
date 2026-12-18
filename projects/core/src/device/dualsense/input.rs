use dp_protocol::controller::{Battery, ChargeState};
use dp_protocol::input::{Buttons, InputState, Motion, Stick, TouchPoint};

use crate::device::Frame;

const USB_INPUT: u8 = 0x01;
const BT_INPUT: u8 = 0x31;

/// Parses one input report, from USB or Bluetooth. Anything else gives `None`.
pub fn parse(report: &[u8]) -> Option<Frame> {
    let payload = match *report.first()? {
        USB_INPUT if report.len() >= 64 => &report[1..],
        BT_INPUT if report.len() >= 78 => &report[2..],
        _ => return None,
    };
    Some(parse_payload(payload))
}

fn parse_payload(p: &[u8]) -> Frame {
    let mut buttons = Buttons::empty();
    buttons.set_hat(p[7] & 0x0F);
    let b0 = p[7];
    let b1 = p[8];
    let b2 = p[9];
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
    buttons.set(Buttons::MUTE, b2 & 0x04 != 0);
    buttons.set(Buttons::FN_LEFT, b2 & 0x10 != 0);
    buttons.set(Buttons::FN_RIGHT, b2 & 0x20 != 0);
    buttons.set(Buttons::PADDLE_LEFT, b2 & 0x40 != 0);
    buttons.set(Buttons::PADDLE_RIGHT, b2 & 0x80 != 0);

    let i16_at = |i: usize| i16::from_le_bytes([p[i], p[i + 1]]);
    let input = InputState {
        left_stick: Stick { x: p[0], y: p[1] },
        right_stick: Stick { x: p[2], y: p[3] },
        left_trigger: p[4],
        right_trigger: p[5],
        buttons,
        touch: [touch(&p[32..36]), touch(&p[36..40])],
        motion: Motion {
            gyro: [i16_at(15), i16_at(17), i16_at(19)],
            accel: [i16_at(21), i16_at(23), i16_at(25)],
        },
    };
    Frame { input, battery: battery(p[52]) }
}

fn touch(b: &[u8]) -> TouchPoint {
    TouchPoint {
        active: b[0] & 0x80 == 0,
        x: b[1] as u16 | ((b[2] as u16 & 0x0F) << 8),
        y: (b[2] as u16 >> 4) | ((b[3] as u16) << 4),
    }
}

fn battery(status: u8) -> Option<Battery> {
    let level = status & 0x0F;
    let charge = match status >> 4 {
        0x0 => ChargeState::Discharging,
        0x1 => ChargeState::Charging,
        0x2 => return Some(Battery { percent: 100, charge: ChargeState::Full }),
        _ => return None,
    };
    Some(Battery { percent: (level * 10 + 5).min(100), charge })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usb_report() -> [u8; 64] {
        let mut r = [0u8; 64];
        r[0] = USB_INPUT;
        r[1..5].copy_from_slice(&[128, 128, 128, 128]);
        r[8] = 0x08; // hat centred
        r[33] = 0x80; // no touch
        r[37] = 0x80;
        r
    }

    #[test]
    fn usb_l2_sweep_keeps_both_virtual_cameras_neutral() {
        use crate::emulation::{ds4_report, xbox_gamepad};
        let settings = dp_protocol::settings::ControllerSettings::default();
        let mut raw = usb_report();
        for l2 in (0..=255).chain((0..=255).rev()) {
            raw[5] = l2;
            raw[9] = if l2 > 0 { 4 } else { 0 };
            let input = parse(&raw).unwrap().input;
            assert_eq!(input.right_stick, Stick { x: 128, y: 128 });
            let xbox = xbox_gamepad(&input, &settings).to_report();
            assert_eq!(xbox[4], l2);
            assert_eq!(xbox[10..14], [0; 4], "L2={l2}");
            let ds4 = ds4_report(&input, &settings, None, 0, 0);
            assert_eq!(ds4[7], l2);
            assert_eq!(ds4[2..4], [128, 128]);
        }
    }

    #[test]
    fn idle_usb_report() {
        let frame = parse(&usb_report()).unwrap();
        assert_eq!(frame.input.buttons, Buttons::empty());
        assert_eq!(frame.input.left_stick, Stick { x: 128, y: 128 });
        assert!(!frame.input.touch[0].active);
    }

    #[test]
    fn buttons_triggers_touch_and_battery() {
        let mut r = usb_report();
        r[5] = 200; // L2
        r[8] = 0x20 | 0x02; // cross, hat right
        r[9] = 0x01 | 0x20; // L1, options
        r[10] = 0x04; // mute
        r[16] = 0x10; // gyro x low byte
        r[33] = 0x01; // touch 0 active, id 1
        r[34] = 0x80; // x low
        r[35] = 0x37; // x high nibble 7, y low nibble 3
        r[36] = 0x10; // y high
        r[53] = 0x14; // charging, level 4
        let f = parse(&r).unwrap();
        assert_eq!(f.input.left_trigger, 200);
        assert!(f.input.buttons.contains(Buttons::SOUTH | Buttons::DPAD_RIGHT | Buttons::L1));
        assert!(f.input.buttons.contains(Buttons::START | Buttons::MUTE));
        assert_eq!(f.input.motion.gyro[0], 0x10);
        assert!(f.input.touch[0].active);
        assert_eq!(f.input.touch[0].x, 0x780);
        assert_eq!(f.input.touch[0].y, 0x103);
        assert_eq!(f.battery, Some(Battery { percent: 45, charge: ChargeState::Charging }));
    }

    #[test]
    fn bluetooth_report_is_shifted_by_one() {
        let usb = usb_report();
        let mut bt = [0u8; 78];
        bt[0] = BT_INPUT;
        bt[2..65].copy_from_slice(&usb[1..64]);
        assert_eq!(parse(&bt), parse(&usb));
    }

    #[test]
    fn basic_bluetooth_report_is_ignored() {
        assert_eq!(parse(&[0x01, 0, 0, 0, 0, 0, 0, 0, 0, 0]), None);
    }
}
