//! What the player is doing with a controller right now, in one model-independent shape.

mod buttons;
mod state;

pub use buttons::Buttons;
pub use state::{InputState, Motion, Stick, TouchPoint};
