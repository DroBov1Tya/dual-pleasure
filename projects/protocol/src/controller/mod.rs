//! What a connected controller is: who it is, what model, over which link, and how it is
//! doing right now.

mod id;
mod info;
mod kind;
mod telemetry;

pub use id::ControllerId;
pub use info::{Battery, ChargeState, ControllerDetails, ControllerInfo, EmulationState, HapticsState};
pub use kind::{ControllerKind, Transport};
pub use telemetry::{Telemetry, XboxTrace};
