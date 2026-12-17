//! What the engine sends back to a controller: rumble, lights and adaptive trigger effects.

mod light;
mod rumble;
mod state;
mod trigger;

pub use light::{Color, LightEffect, LightSettings, MicLed, PlayerLedBrightness, PlayerLeds};
pub use rumble::Rumble;
pub use state::FeedbackState;
pub use trigger::{TriggerEffect, TriggerSide};
