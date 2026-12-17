use dp_protocol::input::{Buttons, InputState, Stick};

const UP: u16 = 0x0001;
const DOWN: u16 = 0x0002;
const LEFT: u16 = 0x0004;
const RIGHT: u16 = 0x0008;
const START: u16 = 0x0010;
const BACK: u16 = 0x0020;
const LTHUMB: u16 = 0x0040;
const RTHUMB: u16 = 0x0080;
const LB: u16 = 0x0100;
const RB: u16 = 0x0200;
const GUIDE: u16 = 0x0400;
const A: u16 = 0x1000;
const B: u16 = 0x2000;
const X: u16 = 0x4000;
const Y: u16 = 0x8000;

/// Turns an XInput gamepad state into the common input shape.
pub fn from_gamepad(buttons: u16, lt: u8, rt: u8, lx: i16, ly: i16, rx: i16, ry: i16) -> InputState {
    let mut b = Buttons::empty();
    let pairs = [
        (UP, Buttons::DPAD_UP),
        (DOWN, Buttons::DPAD_DOWN),
        (LEFT, Buttons::DPAD_LEFT),
        (RIGHT, Buttons::DPAD_RIGHT),
        (START, Buttons::START),
        (BACK, Buttons::SELECT),
        (LTHUMB, Buttons::L3),
        (RTHUMB, Buttons::R3),
        (LB, Buttons::L1),
        (RB, Buttons::R1),
        (GUIDE, Buttons::HOME),
        (A, Buttons::SOUTH),
        (B, Buttons::EAST),
        (X, Buttons::WEST),
        (Y, Buttons::NORTH),
    ];
    for (bit, button) in pairs {
        b.set(button, buttons & bit != 0);
    }
    b.set(Buttons::L2, lt > 30);
    b.set(Buttons::R2, rt > 30);
    InputState {
        left_stick: stick(lx, ly),
        right_stick: stick(rx, ry),
        left_trigger: lt,
        right_trigger: rt,
        buttons: b,
        ..InputState::default()
    }
}

/// XInput axes are signed with y up; the common shape is 0..=255 with y down.
fn stick(x: i16, y: i16) -> Stick {
    let unsigned = |v: i16| ((v as i32 + 32768) >> 8) as u8;
    Stick { x: unsigned(x), y: 255 - unsigned(y) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axes_and_buttons() {
        let s = from_gamepad(A | UP, 255, 0, i16::MIN, i16::MAX, 0, 0);
        assert!(s.buttons.contains(Buttons::SOUTH | Buttons::DPAD_UP | Buttons::L2));
        assert_eq!(s.left_stick, Stick { x: 0, y: 0 });
        assert_eq!(s.right_stick, Stick { x: 128, y: 127 });
    }
}
