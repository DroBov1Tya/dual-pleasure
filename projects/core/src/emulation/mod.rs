//! Virtual pads: a physical controller mirrored as an Xbox 360 or DualShock 4 pad through
//! ViGEmBus, so games that know only those see it, and what games send back to the mirror.

mod bus;
mod mapping;
mod pad;
mod slot;
pub mod usbip;

pub use bus::{Bus, BusError};
pub use pad::{GameFeedback, VirtualPad};
pub use slot::BusSlot;
