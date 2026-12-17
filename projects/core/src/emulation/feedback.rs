//! What a game sent to a virtual pad.

use dp_protocol::feedback::{Color, Rumble};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GameFeedback {
    pub rumble: Rumble,
    /// Only a DualShock 4 carries a light bar colour.
    pub light: Option<Color>,
    /// The player slot the game or Windows gave the pad (0..=3), when it says.
    pub player: Option<u32>,
}
