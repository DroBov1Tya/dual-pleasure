//! The DualSense and DualSense Edge: input reports, output reports and adaptive triggers.

pub mod haptics;
mod input;
mod output;
mod trigger;
pub mod wired;

use dp_protocol::controller::Transport;
use hidapi::HidDevice;

pub use input::parse;
pub use trigger::trigger_zones;
pub use output::{Output, WiredFeedback, release_usb};

/// Feature report that carries the pad's Bluetooth address.
const FEATURE_PAIRING: u8 = 0x09;
/// Feature report with the firmware versions.
const FEATURE_FIRMWARE: u8 = 0x20;
/// The update version from which the improved rumble emulation works (as SDL gates it).
const VIBRATION_V2_SINCE: u16 = 0x0224;

/// What the pad told us while getting ready.
pub struct Prepared {
    /// The pad answered at all: a paired pad that is switched off stays listed by Windows
    /// over Bluetooth, but answers nothing.
    pub reachable: bool,
    pub mac: Option<[u8; 6]>,
    /// The firmware supports the improved rumble emulation.
    pub vibration_v2: bool,
    /// The firmware's update version, as 0x0224 for 2.24.
    pub firmware: Option<u16>,
}
/// Feature report whose read switches a Bluetooth pad to full reports.
const FEATURE_CALIBRATION: u8 = 0x05;

/// Gets the pad ready to talk and learns its address and firmware. Reading these feature
/// reports also switches a Bluetooth pad to full reports.
pub fn prepare(device: &HidDevice, transport: Transport, edge: bool) -> Prepared {
    let mac = read_mac(device, transport);
    let firmware = firmware_update_version(device);
    let reachable = mac.is_some() || firmware.is_some();
    let vibration_v2 = edge || match firmware {
        Some(version) => version >= VIBRATION_V2_SINCE,
        // SDL's choice: assume a Bluetooth pad is recent enough.
        None => transport == Transport::Bluetooth,
    };
    tracing::debug!(?mac, vibration_v2, "DualSense ready");
    Prepared { reachable, mac, vibration_v2, firmware }
}

fn firmware_update_version(device: &HidDevice) -> Option<u16> {
    let mut buf = [0u8; 64];
    buf[0] = FEATURE_FIRMWARE;
    match device.get_feature_report(&mut buf) {
        Ok(n) if n >= 46 => Some(u16::from_le_bytes([buf[44], buf[45]])),
        _ => None,
    }
}

fn read_mac(device: &HidDevice, transport: Transport) -> Option<[u8; 6]> {
    if transport == Transport::Bluetooth {
        let mut buf = [0u8; 41];
        buf[0] = FEATURE_CALIBRATION;
        if let Err(err) = device.get_feature_report(&mut buf) {
            tracing::warn!(%err, "DualSense did not give its calibration; reports may stay basic");
        }
    }
    let mut buf = [0u8; 20];
    buf[0] = FEATURE_PAIRING;
    match device.get_feature_report(&mut buf) {
        Ok(n) if n >= 7 => {
            let mut mac = [0u8; 6];
            for (i, byte) in mac.iter_mut().enumerate() {
                *byte = buf[6 - i];
            }
            (mac != [0; 6]).then_some(mac)
        }
        _ => None,
    }
}
