//! Control transfers: the standard requests, HID class requests, and the audio class
//! requests for volume, mute and sample rate.

use tokio::sync::oneshot;

use super::descriptors::{self, INTERFACE_AUDIO_CONTROL, INTERFACE_HID};
use super::VirtualDualSense;
use crate::emulation::usbip::gadget::{Control, Setup};
use crate::emulation::usbip::{FeatureRequest, ToPad};

const STANDARD: u8 = 0;
const CLASS: u8 = 1;
const TO_INTERFACE: u8 = 1;
const TO_ENDPOINT: u8 = 2;

// Standard requests.
const GET_STATUS: u8 = 0x00;
const CLEAR_FEATURE: u8 = 0x01;
const SET_FEATURE: u8 = 0x03;
const GET_DESCRIPTOR: u8 = 0x06;
const GET_CONFIGURATION: u8 = 0x08;
const SET_CONFIGURATION: u8 = 0x09;
const GET_INTERFACE: u8 = 0x0A;
const SET_INTERFACE: u8 = 0x0B;

// HID class requests.
const GET_REPORT: u8 = 0x01;
const GET_IDLE: u8 = 0x02;
const GET_PROTOCOL: u8 = 0x03;
const SET_REPORT: u8 = 0x09;
const SET_IDLE: u8 = 0x0A;
const SET_PROTOCOL: u8 = 0x0B;
const REPORT_OUTPUT: u8 = 2;
const REPORT_FEATURE: u8 = 3;

// Audio class requests.
const SET_CUR: u8 = 0x01;
const GET_CUR: u8 = 0x81;
const GET_MIN: u8 = 0x82;
const GET_MAX: u8 = 0x83;
const GET_RES: u8 = 0x84;
const MUTE: u16 = 1;
const VOLUME: u16 = 2;

/// A high-speed device also describes itself at the other speed.
const DEVICE_QUALIFIER: [u8; 10] = [0x0A, 0x06, 0x00, 0x02, 0x00, 0x00, 0x00, 0x40, 0x01, 0x00];
const SAMPLE_RATE_48K: [u8; 3] = [0x80, 0xBB, 0x00];

pub fn handle(pad: &mut VirtualDualSense, s: Setup, data: &[u8]) -> Control {
    match (s.kind(), s.recipient()) {
        (STANDARD, _) => standard(pad, s),
        (CLASS, TO_INTERFACE) if s.index & 0xFF == INTERFACE_HID => hid(pad, s, data),
        (CLASS, TO_INTERFACE) if s.index & 0xFF == INTERFACE_AUDIO_CONTROL => audio_unit(pad, s, data),
        (CLASS, TO_ENDPOINT) => audio_endpoint(s),
        _ => Control::Stall,
    }
}

fn standard(pad: &mut VirtualDualSense, s: Setup) -> Control {
    let kind = (s.value >> 8) as u8;
    let index = (s.value & 0xFF) as u8;
    match s.request {
        GET_DESCRIPTOR => match kind {
            0x01 => Control::Data(descriptors::DEVICE.to_vec()),
            0x02 => Control::Data(descriptors::CONFIGURATION.to_vec()),
            0x03 => descriptors::string(index).map(Control::Data).unwrap_or(Control::Stall),
            0x06 => Control::Data(DEVICE_QUALIFIER.to_vec()),
            0x21 => Control::Data(descriptors::hid().to_vec()),
            0x22 => Control::Data(descriptors::HID_REPORT.to_vec()),
            _ => Control::Stall,
        },
        GET_STATUS => Control::Data(vec![0, 0]),
        GET_CONFIGURATION => Control::Data(vec![1]),
        SET_CONFIGURATION | CLEAR_FEATURE | SET_FEATURE => Control::Data(vec![]),
        GET_INTERFACE => {
            let i = (s.index & 0xFF) as usize;
            pad.alternates.get(i).map(|a| Control::Data(vec![*a])).unwrap_or(Control::Stall)
        }
        SET_INTERFACE => {
            if let Some(alt) = pad.alternates.get_mut((s.index & 0xFF) as usize) {
                *alt = s.value as u8;
            }
            Control::Data(vec![])
        }
        _ => Control::Stall,
    }
}

fn hid(pad: &mut VirtualDualSense, s: Setup, data: &[u8]) -> Control {
    let report_type = (s.value >> 8) as u8;
    let id = (s.value & 0xFF) as u8;
    match s.request {
        GET_REPORT if report_type == REPORT_FEATURE => {
            // Asked of the real pad, whose answer arrives later.
            let (reply, answer) = oneshot::channel();
            let request = FeatureRequest { id, len: s.length as usize, reply };
            if pad.to_pad.send(ToPad::Feature(request)).is_err() {
                return Control::Stall;
            }
            Control::Later(answer)
        }
        SET_REPORT if report_type == REPORT_OUTPUT => {
            let _ = pad.to_pad.send(ToPad::Output(data.to_vec()));
            Control::Data(vec![])
        }
        // Feature writes (calibration and the like) are taken and kept from the real pad.
        SET_REPORT => Control::Data(vec![]),
        SET_IDLE | SET_PROTOCOL => Control::Data(vec![]),
        GET_IDLE => Control::Data(vec![0]),
        GET_PROTOCOL => Control::Data(vec![1]),
        _ => Control::Stall,
    }
}

/// Feature unit volume and mute: what the host sets is what it reads back.
fn audio_unit(pad: &mut VirtualDualSense, s: Setup, data: &[u8]) -> Control {
    let selector = s.value >> 8;
    let key = (s.index, s.value);
    match (s.request, selector) {
        (SET_CUR, _) => {
            pad.audio.insert(key, data.to_vec());
            Control::Data(vec![])
        }
        (GET_CUR, MUTE) => Control::Data(pad.audio.get(&key).cloned().unwrap_or_else(|| vec![0])),
        (GET_CUR, VOLUME) => Control::Data(pad.audio.get(&key).cloned().unwrap_or_else(|| vec![0x00, 0x00])),
        // Volume in 1/256 dB: -96 dB to 0 dB in 1 dB steps.
        (GET_MIN, VOLUME) => Control::Data(vec![0x00, 0xA0]),
        (GET_MAX, VOLUME) => Control::Data(vec![0x00, 0x00]),
        (GET_RES, VOLUME) => Control::Data(vec![0x00, 0x01]),
        _ => Control::Stall,
    }
}

fn audio_endpoint(s: Setup) -> Control {
    match s.request {
        SET_CUR => Control::Data(vec![]),
        GET_CUR => Control::Data(SAMPLE_RATE_48K.to_vec()),
        _ => Control::Stall,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex, mpsc};

    use super::*;

    fn setup(request_type: u8, request: u8, value: u16, index: u16, length: u16) -> Setup {
        Setup { request_type, request, value, index, length }
    }

    fn data(c: Control) -> Vec<u8> {
        match c {
            Control::Data(d) => d,
            _ => panic!("expected data"),
        }
    }

    #[test]
    fn descriptors_and_volume() {
        let (tx, _rx) = mpsc::channel();
        let mut pad = VirtualDualSense::new(tx, Arc::new(Mutex::new(None)));
        assert_eq!(data(handle(&mut pad, setup(0x80, GET_DESCRIPTOR, 0x0100, 0, 18), &[])).len(), 18);
        assert_eq!(data(handle(&mut pad, setup(0x81, GET_DESCRIPTOR, 0x2200, 3, 289), &[])).len(), 289);
        assert!(matches!(handle(&mut pad, setup(0x80, GET_DESCRIPTOR, 0x0303, 0, 255), &[]), Control::Stall));

        let volume = setup(0x21, SET_CUR, 0x0200, 0x0200, 2);
        handle(&mut pad, volume, &[0x00, 0xF6]);
        let read = data(handle(&mut pad, setup(0xA1, GET_CUR, 0x0200, 0x0200, 2), &[]));
        assert_eq!(read, vec![0x00, 0xF6]);
        assert_eq!(data(handle(&mut pad, setup(0xA1, GET_MIN, 0x0200, 0x0200, 2), &[])), vec![0x00, 0xA0]);
    }

    #[test]
    fn hid_output_and_feature_go_to_the_pad() {
        let (tx, rx) = mpsc::channel();
        let mut pad = VirtualDualSense::new(tx, Arc::new(Mutex::new(None)));
        let mut report = vec![0u8; 48];
        report[0] = 0x02;
        handle(&mut pad, setup(0x21, SET_REPORT, 0x0202, 3, 48), &report);
        assert!(matches!(rx.try_recv(), Ok(ToPad::Output(r)) if r == report));

        let later = handle(&mut pad, setup(0xA1, GET_REPORT, 0x0305, 3, 41), &[]);
        assert!(matches!(later, Control::Later(_)));
        let Ok(ToPad::Feature(req)) = rx.try_recv() else { panic!("no feature request") };
        assert_eq!((req.id, req.len), (0x05, 41));
    }
}
