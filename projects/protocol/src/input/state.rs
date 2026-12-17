use serde::{Deserialize, Serialize};

use super::Buttons;

/// One frame of a controller's input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InputState {
    pub left_stick: Stick,
    pub right_stick: Stick,
    /// 0 released ..= 255 fully pressed.
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub buttons: Buttons,
    pub touch: [TouchPoint; 2],
    pub motion: Motion,
}

/// A stick position in the pad's raw space: 0..=255 on each axis, 128 centred, y grows down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stick {
    pub x: u8,
    pub y: u8,
}

impl Default for Stick {
    fn default() -> Self {
        Self { x: 128, y: 128 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TouchPoint {
    pub active: bool,
    /// 0..=1919 on DualSense, 0..=1919 on DualShock 4.
    pub x: u16,
    /// 0..=1079 on DualSense, 0..=942 on DualShock 4.
    pub y: u16,
}

/// Raw gyroscope and accelerometer readings, uncalibrated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Motion {
    pub gyro: [i16; 3],
    pub accel: [i16; 3],
}
