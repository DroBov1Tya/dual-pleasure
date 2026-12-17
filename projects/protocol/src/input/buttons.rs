use std::ops::{BitOr, BitOrAssign};

use serde::{Deserialize, Serialize};

/// The pressed buttons, as bits. Face buttons are named by position, so the same bit is
/// Cross on a PlayStation pad and A on an Xbox pad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Buttons(pub u32);

impl Buttons {
    pub const SOUTH: Self = Self(1 << 0);
    pub const EAST: Self = Self(1 << 1);
    pub const WEST: Self = Self(1 << 2);
    pub const NORTH: Self = Self(1 << 3);
    pub const L1: Self = Self(1 << 4);
    pub const R1: Self = Self(1 << 5);
    pub const L2: Self = Self(1 << 6);
    pub const R2: Self = Self(1 << 7);
    /// Create, Share or View.
    pub const SELECT: Self = Self(1 << 8);
    /// Options or Menu.
    pub const START: Self = Self(1 << 9);
    pub const L3: Self = Self(1 << 10);
    pub const R3: Self = Self(1 << 11);
    /// PS or Guide.
    pub const HOME: Self = Self(1 << 12);
    pub const TOUCHPAD: Self = Self(1 << 13);
    pub const MUTE: Self = Self(1 << 14);
    pub const DPAD_UP: Self = Self(1 << 15);
    pub const DPAD_DOWN: Self = Self(1 << 16);
    pub const DPAD_LEFT: Self = Self(1 << 17);
    pub const DPAD_RIGHT: Self = Self(1 << 18);
    /// DualSense Edge function buttons and back paddles.
    pub const FN_LEFT: Self = Self(1 << 19);
    pub const FN_RIGHT: Self = Self(1 << 20);
    pub const PADDLE_LEFT: Self = Self(1 << 21);
    pub const PADDLE_RIGHT: Self = Self(1 << 22);

    pub const fn empty() -> Self {
        Self(0)
    }

    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn set(&mut self, other: Self, on: bool) {
        if on {
            self.0 |= other.0;
        } else {
            self.0 &= !other.0;
        }
    }

    /// Sets the four d-pad bits from a hat value: 0 is up, clockwise in eighths, 8 is centred.
    pub fn set_hat(&mut self, hat: u8) {
        let (up, right, down, left) = match hat {
            0 => (true, false, false, false),
            1 => (true, true, false, false),
            2 => (false, true, false, false),
            3 => (false, true, true, false),
            4 => (false, false, true, false),
            5 => (false, false, true, true),
            6 => (false, false, false, true),
            7 => (true, false, false, true),
            _ => (false, false, false, false),
        };
        self.set(Self::DPAD_UP, up);
        self.set(Self::DPAD_RIGHT, right);
        self.set(Self::DPAD_DOWN, down);
        self.set(Self::DPAD_LEFT, left);
    }
}

impl BitOr for Buttons {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for Buttons {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hat_diagonal_sets_two_directions() {
        let mut b = Buttons::empty();
        b.set_hat(3);
        assert!(b.contains(Buttons::DPAD_RIGHT | Buttons::DPAD_DOWN));
        assert!(!b.contains(Buttons::DPAD_UP));
        b.set_hat(8);
        assert_eq!(b, Buttons::empty());
    }
}
