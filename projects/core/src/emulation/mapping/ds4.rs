use dp_protocol::controller::{Battery, ChargeState};
use dp_protocol::input::{Buttons, InputState};
use dp_protocol::settings::ControllerSettings;

use super::deadzone;

/// The full DualShock 4 input report, without its report id: 63 bytes, the layout ViGEmBus
/// takes in its extended DS4 report. `frame` counts reports; `timestamp` is in the pad's
/// 5.33 µs units.
pub fn ds4_report(
    input: &InputState,
    settings: &ControllerSettings,
    battery: Option<Battery>,
    frame: u8,
    timestamp: u16,
) -> [u8; 63] {
    let mut r = [0u8; 63];
    let left = deadzone(input.left_stick, settings.sticks.left_deadzone);
    let right = deadzone(input.right_stick, settings.sticks.right_deadzone);
    r[0..4].copy_from_slice(&[left.x, left.y, right.x, right.y]);

    let b = input.buttons;
    let mut buttons: u16 = hat(b) as u16;
    let bits = [
        (Buttons::WEST, 4),
        (Buttons::SOUTH, 5),
        (Buttons::EAST, 6),
        (Buttons::NORTH, 7),
        (Buttons::L1, 8),
        (Buttons::R1, 9),
        (Buttons::L2, 10),
        (Buttons::R2, 11),
        (Buttons::SELECT, 12),
        (Buttons::START, 13),
        (Buttons::L3, 14),
        (Buttons::R3, 15),
    ];
    for (button, bit) in bits {
        if b.contains(button) {
            buttons |= 1 << bit;
        }
    }
    r[4..6].copy_from_slice(&buttons.to_le_bytes());
    r[6] = (b.contains(Buttons::HOME) as u8)
        | (b.contains(Buttons::TOUCHPAD) as u8) << 1
        | (frame & 0x3F) << 2;
    r[7] = input.left_trigger;
    r[8] = input.right_trigger;
    r[9..11].copy_from_slice(&timestamp.to_le_bytes());

    for (i, v) in input.motion.gyro.iter().chain(input.motion.accel.iter()).enumerate() {
        r[12 + i * 2..14 + i * 2].copy_from_slice(&v.to_le_bytes());
    }

    r[29] = match battery {
        Some(Battery { charge: ChargeState::Full, .. }) => 0x10 | 11,
        Some(Battery { percent, charge: ChargeState::Charging }) => 0x10 | (percent / 10).min(10),
        Some(Battery { percent, .. }) => (percent / 10).min(10),
        None => 0x10 | 11,
    };

    // One touch packet: its counter, then two contacts.
    r[32] = 1;
    r[33] = frame;
    for (i, point) in input.touch.iter().enumerate() {
        let at = 34 + i * 4;
        // The DualSense pad is 1080 high, the DualShock 4 pad 943.
        let y = (point.y as u32 * 943 / 1080).min(942) as u16;
        let x = point.x.min(1919);
        r[at] = if point.active { i as u8 } else { 0x80 };
        r[at + 1] = (x & 0xFF) as u8;
        r[at + 2] = ((x >> 8) as u8 & 0x0F) | ((y as u8 & 0x0F) << 4);
        r[at + 3] = (y >> 4) as u8;
    }
    r
}

fn hat(b: Buttons) -> u8 {
    let up = b.contains(Buttons::DPAD_UP);
    let down = b.contains(Buttons::DPAD_DOWN);
    let left = b.contains(Buttons::DPAD_LEFT);
    let right = b.contains(Buttons::DPAD_RIGHT);
    match (up, right, down, left) {
        (true, false, false, false) => 0,
        (true, true, false, false) => 1,
        (false, true, false, false) => 2,
        (false, true, true, false) => 3,
        (false, false, true, false) => 4,
        (false, false, true, true) => 5,
        (false, false, false, true) => 6,
        (true, false, false, true) => 7,
        _ => 8,
    }
}

#[cfg(test)]
mod tests {
    use dp_protocol::input::TouchPoint;

    use super::*;
    use crate::device::Frame;

    /// Our own DualShock 4 parser must read back what we write.
    #[test]
    fn round_trips_through_the_ds4_parser() {
        let mut input = InputState::default();
        input.buttons = Buttons::SOUTH | Buttons::DPAD_DOWN | Buttons::DPAD_LEFT | Buttons::R3 | Buttons::HOME;
        input.left_trigger = 77;
        input.motion.gyro = [1, -2, 3];
        input.motion.accel = [400, -500, 8192];
        input.touch[1] = TouchPoint { active: true, x: 1000, y: 540 };
        let mut settings = ControllerSettings::default();
        settings.sticks.left_deadzone = 0;
        settings.sticks.right_deadzone = 0;

        let body = ds4_report(&input, &settings, None, 5, 0);
        let mut usb = [0u8; 64];
        usb[0] = 0x01;
        usb[1..].copy_from_slice(&body);
        let Frame { input: back, .. } = crate::device::parse_ds4_for_tests(&usb).unwrap();

        assert_eq!(back.buttons, input.buttons);
        assert_eq!(back.left_trigger, 77);
        assert_eq!(back.motion, input.motion);
        assert!(!back.touch[0].active);
        assert!(back.touch[1].active);
        assert_eq!(back.touch[1].x, 1000);
        assert_eq!(back.touch[1].y, 471);
    }
}
