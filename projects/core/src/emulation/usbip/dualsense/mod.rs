//! The wired DualSense games are shown. It answers the host like a real pad on a cable and
//! passes what games send it to the real pad's thread: output reports and feature report
//! reads, and the haptic audio on speaker channels 3 and 4.

mod control;
mod descriptors;
mod haptics;

use std::collections::HashMap;
use std::sync::mpsc;

use super::gadget::{Control, Gadget, Setup};
use super::protocol::DeviceInfo;
use super::{HapticsTap, ToPad};


pub const BUSID: &str = "1-1";

pub struct VirtualDualSense {
    to_pad: mpsc::Sender<ToPad>,
    haptics: haptics::Haptics,
    /// Alternate setting of each interface.
    alternates: [u8; 4],
    /// Audio control values the host set, by (request target, selector, channel).
    audio: HashMap<(u16, u16), Vec<u8>>,
}

impl VirtualDualSense {
    pub fn new(to_pad: mpsc::Sender<ToPad>, tap: HapticsTap) -> Self {
        Self { to_pad, haptics: haptics::Haptics::new(tap), alternates: [0; 4], audio: HashMap::new() }
    }
}

impl Gadget for VirtualDualSense {
    fn info(&self) -> DeviceInfo {
        DeviceInfo {
            path: "/sys/devices/dual-pleasure/usb1/1-1".into(),
            busid: BUSID.into(),
            busnum: 1,
            devnum: 1,
            // High speed: the real pad's endpoint intervals are given in microframes.
            speed: 3,
            vendor: descriptors::VENDOR,
            product: descriptors::PRODUCT,
            bcd_device: descriptors::BCD_DEVICE,
            class: 0,
            subclass: 0,
            protocol: 0,
            configuration_value: 1,
            num_configurations: 1,
            interfaces: vec![(1, 1, 0), (1, 2, 0), (1, 2, 0), (3, 0, 0)],
        }
    }

    fn control(&mut self, setup: Setup, data: &[u8]) -> Control {
        control::handle(self, setup, data)
    }

    fn data_out(&mut self, endpoint: u8, data: &[u8]) {
        if endpoint == descriptors::ENDPOINT_HID_OUT {
            let _ = self.to_pad.send(ToPad::Output(data.to_vec()));
        }
    }

    fn iso_out(&mut self, endpoint: u8, packets: &[&[u8]]) {
        if endpoint == descriptors::ENDPOINT_SPEAKER {
            for packet in packets {
                self.haptics.feed(packet);
            }
        }
    }

    fn input_endpoint(&self) -> u8 {
        descriptors::ENDPOINT_HID_IN & 0x0F
    }
}
