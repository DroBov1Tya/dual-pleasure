//! Which HID devices are controllers we drive.

use dp_protocol::controller::{ControllerKind, Transport};
use hidapi::{BusType, DeviceInfo, HidApi};

use super::link;

const SONY: u16 = 0x054C;

pub fn kind_of(vendor: u16, product: u16) -> Option<ControllerKind> {
    match (vendor, product) {
        (SONY, 0x0CE6) => Some(ControllerKind::DualSense),
        (SONY, 0x0DF2) => Some(ControllerKind::DualSenseEdge),
        // First and second revision, and the wireless USB adapter.
        (SONY, 0x05C4 | 0x09CC | 0x0BA0) => Some(ControllerKind::DualShock4),
        _ => None,
    }
}

/// A HID device that is one of ours and is not opened yet.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub path: String,
    pub kind: ControllerKind,
    pub transport: Transport,
    pub serial: Option<String>,
}

/// The controllers the system sees now.
pub fn candidates(api: &HidApi) -> Vec<Candidate> {
    api.device_list().filter_map(candidate).collect()
}

fn candidate(info: &DeviceInfo) -> Option<Candidate> {
    let kind = kind_of(info.vendor_id(), info.product_id())?;
    // The pads expose one gamepad collection; skip anything else they may list.
    if info.usage_page() != 0 && !(info.usage_page() == 0x01 && info.usage() == 0x05) {
        return None;
    }
    let path = info.path().to_string_lossy().into_owned();
    let transport = match info.bus_type() {
        BusType::Bluetooth => Transport::Bluetooth,
        BusType::Usb => Transport::Usb,
        _ if link::path_is_bluetooth(&path) => Transport::Bluetooth,
        _ => Transport::Usb,
    };
    let serial = info.serial_number().filter(|s| !s.is_empty()).map(str::to_owned);
    Some(Candidate { path, kind, transport, serial })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_sony_pads_only() {
        assert_eq!(kind_of(SONY, 0x0CE6), Some(ControllerKind::DualSense));
        assert_eq!(kind_of(SONY, 0x09CC), Some(ControllerKind::DualShock4));
        assert_eq!(kind_of(0x045E, 0x028E), None);
    }
}
