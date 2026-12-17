use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TriggerSide {
    Left,
    Right,
}

/// An adaptive trigger effect of the DualSense.
///
/// Positions are zones of the trigger's travel, 0 at rest ..= 9 fully pulled. Strengths and
/// amplitudes are 1..=8; 0 means "no force" where a list of them is given. Frequencies are
/// in hertz, 1..=255.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum TriggerEffect {
    #[default]
    Off,
    /// Resistance from `start` to the end of travel.
    Feedback { start: u8, strength: u8 },
    /// A wall between `start` and `end` that gives way with a click, like a gun's trigger.
    Weapon { start: u8, end: u8, strength: u8 },
    /// Buzzing from `position` to the end of travel.
    Vibration { position: u8, amplitude: u8, frequency: u8 },
    /// A tension that builds from `start` to `end`, then snaps the trigger back.
    Bow { start: u8, end: u8, strength: u8, snap_force: u8 },
    /// Two taps per cycle, like hooves.
    Galloping { start: u8, end: u8, first_foot: u8, second_foot: u8, frequency: u8 },
    /// Alternating amplitudes between `start` and `end`, like a machine gun.
    Machine { start: u8, end: u8, amplitude_a: u8, amplitude_b: u8, frequency: u8, period: u8 },
    /// Resistance that changes linearly from `start` to `end`.
    Slope { start: u8, end: u8, start_strength: u8, end_strength: u8 },
    /// A resistance for each of the ten zones.
    MultiFeedback { strengths: [u8; 10] },
    /// A vibration amplitude for each of the ten zones.
    MultiVibration { frequency: u8, amplitudes: [u8; 10] },
    /// The eleven bytes of the effect as the controller takes them, for experiments.
    Raw { bytes: [u8; 11] },
}
