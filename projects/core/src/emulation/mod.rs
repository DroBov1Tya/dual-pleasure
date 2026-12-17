//! Virtual pads: a physical controller shown to games as an Xbox 360 pad, a DualShock 4 or a
//! wired DualSense. Each is a real USB device as far as Windows can tell, served by our own
//! USB/IP server and attached by the usbip-win2 driver; no other driver is involved.

mod feedback;
mod mapping;
pub mod usbip;

pub use feedback::GameFeedback;
pub use mapping::{ds4_report, xbox_gamepad};
