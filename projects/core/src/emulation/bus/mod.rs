//! A small ViGEmBus client: connect to the bus, plug Xbox 360 and DualShock 4 targets, feed
//! them reports and hear what games send back (rumble, LED slot, DS4 light bar).
//!
//! Written against the bus's IOCTL interface, after the MIT-licensed `vigem-client` crate and
//! ViGEmClient, because those lack DS4 notifications and the extended DS4 report.

mod error;
#[cfg(windows)]
mod system;
#[cfg(not(windows))]
mod unsupported;

#[cfg(windows)]
use system as imp;
#[cfg(not(windows))]
use unsupported as imp;

use std::sync::Arc;

use dp_protocol::feedback::Color;

pub use error::BusError;

use super::mapping::xbox::XGamepad;

/// A connection to ViGEmBus, shared by every virtual pad.
pub struct Bus {
    #[cfg_attr(not(windows), allow(dead_code))]
    inner: imp::Bus,
}

impl Bus {
    pub fn connect() -> Result<Arc<Self>, BusError> {
        Ok(Arc::new(Self { inner: imp::Bus::connect()? }))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetKind {
    Xbox360,
    DualShock4,
}

/// What a game sent to a virtual pad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Notification {
    pub large_motor: u8,
    pub small_motor: u8,
    /// DS4 only: the light bar colour the game asked for.
    pub light: Option<Color>,
}

/// One plugged-in virtual pad. Unplugged when dropped.
pub struct Target {
    #[cfg_attr(not(windows), allow(dead_code))]
    inner: imp::Target,
}

impl Target {
    pub fn plug(
        bus: &Arc<Bus>,
        kind: TargetKind,
        on_notification: impl FnMut(Notification) + Send + 'static,
    ) -> Result<Self, BusError> {
        Ok(Self { inner: imp::Target::plug(bus.clone(), kind, Box::new(on_notification))? })
    }

    pub fn submit_xbox(&mut self, report: &XGamepad) -> Result<(), BusError> {
        self.inner.submit_xbox(report)
    }

    /// Takes the 63-byte DS4 report; falls back to the basic report on old buses.
    pub fn submit_ds4(&mut self, report: &[u8; 63]) -> Result<(), BusError> {
        self.inner.submit_ds4(report)
    }

    /// The XInput slot of an Xbox 360 target, once Windows has given it one.
    pub fn user_index(&mut self) -> Option<u32> {
        self.inner.user_index()
    }
}
