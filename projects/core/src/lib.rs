//! The engine of Dual Pleasure. It finds controllers, reads them, mirrors them as virtual
//! pads, and drives their rumble, lights and adaptive triggers. Clients reach it through
//! [`Engine`] and speak the words of `dp_protocol`.

mod app;
mod device;
mod emulation;
mod haptics;
mod platform;
mod remote;
mod session;
mod settings;

pub use app::Engine;
pub use device::dualsense::trigger_zones;
