//! One opened controller: its HID handle and the model code that speaks to it.

use anyhow::{Context, Result};
use dp_protocol::controller::{ControllerDetails, ControllerId, ControllerKind, Transport};
use hidapi::{HidApi, HidDevice};

use super::generic::Generic;
use super::{Candidate, Command, Frame, dualsense, dualshock4};

enum Model {
    DualSense(dualsense::Output),
    DualShock4(dualshock4::Output),
    Generic(Box<Generic>),
}

/// The model-specific half of a controller.
pub struct Driver {
    model: Model,
}

impl Driver {
    pub fn parse(&mut self, report: &[u8]) -> Option<Frame> {
        match &mut self.model {
            Model::DualSense(_) => dualsense::parse(report),
            Model::DualShock4(_) => dualshock4::parse(report),
            Model::Generic(pad) => pad.parse(report),
        }
    }

    /// The output report for `cmd`; empty for a pad we cannot send feedback to.
    pub fn encode(&mut self, cmd: &Command) -> Vec<u8> {
        match &mut self.model {
            Model::DualSense(out) => out.encode(cmd),
            Model::DualShock4(out) => out.encode(cmd),
            Model::Generic(_) => Vec::new(),
        }
    }

    /// How a generic gamepad was read, once its first report has arrived.
    pub fn layout(&self) -> Option<String> {
        match &self.model {
            Model::Generic(pad) => pad.describe(),
            _ => None,
        }
    }

    /// A game's output report for the wired pad, rewritten for this pad's link. `None` when
    /// the pad is no DualSense or the report is not an output report.
    pub fn forward_wired_output(&mut self, usb_report: &[u8]) -> Option<Vec<u8>> {
        let Model::DualSense(out) = &mut self.model else { return None };
        let common = dualsense::wired::common_from_usb_output(usb_report)?;
        Some(out.wrap_game(&common))
    }
}

/// A controller opened and named, ready for a session.
pub struct Opened {
    pub id: ControllerId,
    pub kind: ControllerKind,
    pub transport: Transport,
    pub path: String,
    pub device: HidDevice,
    pub driver: Driver,
    pub details: ControllerDetails,
}

impl Opened {
    pub fn open(api: &HidApi, candidate: &Candidate) -> Result<Self> {
        let path = std::ffi::CString::new(candidate.path.clone()).context("device path")?;
        let device = api
            .open_path(&path)
            .with_context(|| format!("opening {}", candidate.kind.display_name()))?;
        device.set_blocking_mode(true).ok();

        let mut firmware = None;
        let (reachable, mac, model) = match candidate.kind {
            ControllerKind::DualSense | ControllerKind::DualSenseEdge => {
                let edge = candidate.kind == ControllerKind::DualSenseEdge;
                let prepared = dualsense::prepare(&device, candidate.transport, edge);
                firmware = prepared.firmware.map(|v| format!("{:x}.{:02x}", v >> 8, v & 0xFF));
                (
                    prepared.reachable,
                    prepared.mac,
                    Model::DualSense(dualsense::Output::new(candidate.transport, prepared.vibration_v2)),
                )
            }
            ControllerKind::DualShock4 => {
                let (reachable, mac) = dualshock4::prepare(&device, candidate.transport, candidate.serial.as_deref());
                (reachable, mac, Model::DualShock4(dualshock4::Output::new(candidate.transport)))
            }
            ControllerKind::Generic => {
                let pad = Generic::open(&device).context("the gamepad gave no usable report descriptor")?;
                (true, None, Model::Generic(Box::new(pad)))
            }
            ControllerKind::Xbox => anyhow::bail!("Xbox pads are read through XInput"),
        };
        if !reachable && candidate.transport == Transport::Bluetooth {
            anyhow::bail!("{} is paired but not answering", candidate.kind.display_name());
        }
        let id = match (mac, &candidate.serial) {
            (Some(mac), _) => ControllerId::from_mac(mac),
            // A generic pad keeps its profile by model and serial when it has one.
            (None, Some(serial)) if candidate.kind == ControllerKind::Generic => {
                ControllerId(format!("hid-{:04x}{:04x}-{}", candidate.vendor, candidate.product, serial.to_lowercase()))
            }
            (None, _) => ControllerId(format!(
                "hid-{:04x}{:04x}-{:08x}",
                candidate.vendor,
                candidate.product,
                crc32fast::hash(candidate.path.as_bytes())
            )),
        };
        let connected_at_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let details = ControllerDetails {
            name: candidate.name.clone(),
            manufacturer: candidate.manufacturer.clone(),
            vendor_id: candidate.vendor,
            product_id: candidate.product,
            serial: candidate.serial.clone(),
            firmware,
            path: Some(candidate.path.clone()),
            connected_at_ms,
            virtual_port: None,
            layout: None,
        };
        Ok(Self {
            id,
            kind: candidate.kind,
            transport: candidate.transport,
            path: candidate.path.clone(),
            device,
            driver: Driver { model },
            details,
        })
    }
}
