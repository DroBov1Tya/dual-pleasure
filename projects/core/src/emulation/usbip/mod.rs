//! A virtual wired DualSense, served over USB/IP and attached by usbip-win2. Games that
//! support the DualSense natively see a pad on a cable; what they send it (triggers, lights,
//! haptic audio) is carried to the real pad over Bluetooth.

mod attach;
mod dualsense;
mod gadget;
mod protocol;
mod server;
#[cfg(test)]
mod tests;
mod wired;

use std::sync::{Arc, Mutex};

use ringbuf::HeapProd;
use tokio::sync::oneshot;

pub use wired::{WiredPad, WiredState};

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
