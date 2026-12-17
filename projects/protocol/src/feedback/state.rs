use serde::{Deserialize, Serialize};

use super::{Color, Rumble, TriggerEffect};

/// What the engine last sent to a controller, so a client can show that feedback works.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FeedbackState {
    pub rumble: Rumble,
    /// What the game asked for, before intensity scaling.
    pub game_rumble: Rumble,
    pub light: Color,
    pub player_leds: u8,
    pub mic_led: bool,
    pub left_trigger: TriggerEffect,
    pub right_trigger: TriggerEffect,
    /// How hard the actuators are driven by sound right now, 0..=255.
    pub haptics_level: u8,
}
