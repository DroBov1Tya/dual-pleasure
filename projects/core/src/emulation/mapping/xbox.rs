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

/// 0..=255 onto the full signed range: 0 is -32768, 255 is 32767.
fn axis(v: u8) -> i16 {
    (((v as i32) << 8 | v as i32) - 32768) as i16
}

/// The same with y flipped: XInput's y grows up.
fn axis_inverted(v: u8) -> i16 {
    (32767 - ((v as i32) << 8 | v as i32)) as i16
}

#[cfg(test)]
mod tests {
    use dp_protocol::input::Stick;

    use super::*;

    #[test]
    fn axes_reach_both_ends() {
        assert_eq!((axis(0), axis(255)), (i16::MIN, i16::MAX));
        assert_eq!((axis_inverted(0), axis_inverted(255)), (i16::MAX, i16::MIN));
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
