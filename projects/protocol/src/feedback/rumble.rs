use serde::{Deserialize, Serialize};

/// The two classic rumble motors, as an XInput game drives them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rumble {
    /// The heavy, low-frequency motor on the left of the grip.
    pub large: u8,
    /// The light, high-frequency motor on the right of the grip.
    pub small: u8,
}

impl Rumble {
    pub const OFF: Self = Self { large: 0, small: 0 };

    pub fn is_off(self) -> bool {
        self.large == 0 && self.small == 0
    }

    /// Scales both motors by `percent` (100 leaves them alone, 200 doubles them).
    pub fn scaled(self, percent: u16) -> Self {
        let scale = |v: u8| ((v as u32 * percent as u32) / 100).min(255) as u8;
        Self { large: scale(self.large), small: scale(self.small) }
    }

    pub fn max(self, other: Self) -> Self {
        Self { large: self.large.max(other.large), small: self.small.max(other.small) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaling_saturates() {
        let r = Rumble { large: 200, small: 10 }.scaled(150);
        assert_eq!(r, Rumble { large: 255, small: 15 });
    }
}
