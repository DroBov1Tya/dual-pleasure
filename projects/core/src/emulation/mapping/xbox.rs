use dp_protocol::input::{Buttons, InputState};
use dp_protocol::settings::{ControllerSettings, TouchpadClick};

use super::deadzone;

/// The XUSB report a virtual Xbox 360 pad takes: buttons, triggers, then four signed axes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct XGamepad {
    pub buttons: u16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub thumb_lx: i16,
    pub thumb_ly: i16,
    pub thumb_rx: i16,
    pub thumb_ry: i16,
}

impl XGamepad {
    /// The 20-byte report a wired Xbox 360 pad sends on its interrupt IN endpoint.
    pub fn to_report(self) -> [u8; 20] {
        let mut r = [0u8; 20];
        r[1] = 0x14;
        r[2..4].copy_from_slice(&self.buttons.to_le_bytes());
        r[4] = self.left_trigger;
        r[5] = self.right_trigger;
        for (i, v) in [self.thumb_lx, self.thumb_ly, self.thumb_rx, self.thumb_ry].iter().enumerate() {
            r[6 + i * 2..8 + i * 2].copy_from_slice(&v.to_le_bytes());
        }
        r
    }
}

const PAIRS: [(Buttons, u16); 15] = [
    (Buttons::DPAD_UP, 0x0001),
    (Buttons::DPAD_DOWN, 0x0002),
    (Buttons::DPAD_LEFT, 0x0004),
    (Buttons::DPAD_RIGHT, 0x0008),
    (Buttons::START, 0x0010),
    (Buttons::SELECT, 0x0020),
    (Buttons::L3, 0x0040),
    (Buttons::R3, 0x0080),
    (Buttons::L1, 0x0100),
    (Buttons::R1, 0x0200),
    (Buttons::HOME, 0x0400),
    (Buttons::SOUTH, 0x1000),
    (Buttons::EAST, 0x2000),
    (Buttons::WEST, 0x4000),
    (Buttons::NORTH, 0x8000),
];
const BACK: u16 = 0x0020;
const GUIDE: u16 = 0x0400;

pub fn xbox_gamepad(input: &InputState, settings: &ControllerSettings) -> XGamepad {
    let mut buttons = 0u16;
    for (button, bit) in PAIRS {
        if input.buttons.contains(button) {
            buttons |= bit;
        }
    }
    if input.buttons.contains(Buttons::TOUCHPAD) {
        buttons |= match settings.touchpad_click {
            TouchpadClick::Back => BACK,
            TouchpadClick::Guide => GUIDE,
            TouchpadClick::None => 0,
        };
    }
    let left = deadzone(input.left_stick, settings.sticks.left_deadzone);
    let right = deadzone(input.right_stick, settings.sticks.right_deadzone);
    XGamepad {
        buttons,
        left_trigger: input.left_trigger,
        right_trigger: input.right_trigger,
        thumb_lx: axis(left.x),
        thumb_ly: axis_inverted(left.y),
        thumb_rx: axis(right.x),
        thumb_ry: axis_inverted(right.y),
    }
}

/// Both centre codes must be exactly zero, including after Y inversion.
fn axis(v: u8) -> i16 {
    match v {
        0..=126 => ((i32::from(v) - 127) * 32768 / 127) as i16,
        127 | 128 => 0,
        _ => ((i32::from(v) - 128) * 32767 / 127) as i16,
    }
}

fn axis_inverted(v: u8) -> i16 {
    axis(255 - v)
}

#[cfg(test)]
mod tests {
    use dp_protocol::input::Stick;

    use super::*;

    #[test]
    fn axes_reach_both_ends() {
        for v in [127, 128] {
            assert_eq!((axis(v), axis_inverted(v)), (0, 0));
        }
        for v in 1..=255 {
            assert!(axis(v - 1) <= axis(v));
        }
        assert_eq!((axis(0), axis(255)), (i16::MIN, i16::MAX));
        assert_eq!((axis_inverted(0), axis_inverted(255)), (i16::MAX, i16::MIN));
    }

    #[test]
    fn report_layout() {
        let pad = XGamepad { buttons: 0x1001, left_trigger: 7, right_trigger: 9, thumb_lx: -2, thumb_ly: 3, thumb_rx: 0, thumb_ry: i16::MAX };
        let r = pad.to_report();
        assert_eq!(&r[..6], &[0x00, 0x14, 0x01, 0x10, 7, 9]);
        assert_eq!(&r[6..8], &(-2i16).to_le_bytes());
        assert_eq!(&r[12..14], &i16::MAX.to_le_bytes());
        assert_eq!(&r[14..], &[0; 6]);
    }

    #[test]
    fn buttons_and_touchpad() {
        let mut input = InputState::default();
        input.buttons = Buttons::SOUTH | Buttons::TOUCHPAD | Buttons::HOME;
        input.left_stick = Stick { x: 255, y: 0 };
        let mut settings = ControllerSettings::default();
        settings.sticks.left_deadzone = 0;
        let pad = xbox_gamepad(&input, &settings);
        assert_eq!(pad.buttons, 0x1000 | BACK | GUIDE);
        assert_eq!((pad.thumb_lx, pad.thumb_ly), (i16::MAX, i16::MAX));
    }
}
