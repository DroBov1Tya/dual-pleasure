//! Virtual USB pads, served over USB/IP and attached by usbip-win2: an Xbox 360 pad, a
//! DualShock 4, or a wired DualSense. To Windows and games each is a real USB device; what
//! games send it comes back to the real pad.

mod attach;
mod dualsense;
mod dualshock4;
mod gadget;
mod pad;
mod protocol;
mod server;
#[cfg(test)]
mod tests;
mod xbox360;

use std::sync::{Arc, Mutex};

use ringbuf::HeapProd;
use tokio::sync::oneshot;

pub use pad::{PadState, UsbipPad};

/// Whether a controller is one of our own virtual pads (the DualShock 4 reports our address).
pub fn is_own_virtual(id: &dp_protocol::controller::ControllerId) -> bool {
    id == &dp_protocol::controller::ControllerId::from_mac(dualshock4::OWN_MAC)
}

/// Every virtual pad is alone on its own server, at this bus id.
const BUSID: &str = "1-1";

/// Whether usbip-win2 is installed.
pub fn driver_state() -> dp_protocol::system::DriverState {
    use dp_protocol::system::DriverState;
    match (cfg!(windows), attach::Usbip::detect()) {
        (false, _) => DriverState::Unsupported,
        (true, Some(_)) => DriverState::Ready,
        (true, None) => DriverState::Missing,
    }
}

/// What the virtual pad asks of the real one.
pub enum ToPad {
    /// An output report a game wrote (USB layout, id 0x02).
    Output(Vec<u8>),
    Feature(FeatureRequest),
}

/// A feature report read, answered from the real pad.
pub struct FeatureRequest {
    pub id: u8,
    pub len: usize,
    pub reply: oneshot::Sender<Option<Vec<u8>>>,
}

/// Where the game's haptics go: a ring buffer of 3 kHz stereo, when someone listens.
pub type HapticsTap = Arc<Mutex<Option<HeapProd<f32>>>>;
