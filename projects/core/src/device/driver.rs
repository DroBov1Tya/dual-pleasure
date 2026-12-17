//! One opened controller: its HID handle and the model code that speaks to it.

use anyhow::{Context, Result};
use dp_protocol::controller::{ControllerId, ControllerKind, Transport};
use hidapi::{HidApi, HidDevice};

use super::{Candidate, Command, Frame, dualsense, dualshock4};

enum Model {
    DualSense(dualsense::Output),
    DualShock4(dualshock4::Output),
}

/// The model-specific half of a controller.
pub struct Driver {
    model: Model,
}

impl Driver {
    pub fn parse(&self, report: &[u8]) -> Option<Frame> {
        match self.model {
            Model::DualSense(_) => dualsense::parse(report),
            Model::DualShock4(_) => dualshock4::parse(report),
        }
    }

    pub fn encode(&mut self, cmd: &Command) -> Vec<u8> {
        match &mut self.model {
            Model::DualSense(out) => out.encode(cmd),
            Model::DualShock4(out) => out.encode(cmd),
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
}

impl Opened {
    pub fn open(api: &HidApi, candidate: &Candidate) -> Result<Self> {
        let path = std::ffi::CString::new(candidate.path.clone()).context("device path")?;
        let device = api
            .open_path(&path)
            .with_context(|| format!("opening {}", candidate.kind.display_name()))?;
        device.set_blocking_mode(true).ok();

        let (reachable, mac, model) = match candidate.kind {
            ControllerKind::DualSense | ControllerKind::DualSenseEdge => {
                let edge = candidate.kind == ControllerKind::DualSenseEdge;
                let prepared = dualsense::prepare(&device, candidate.transport, edge);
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
            ControllerKind::Xbox => anyhow::bail!("Xbox pads are read through XInput"),
        };
        if !reachable && candidate.transport == Transport::Bluetooth {
            anyhow::bail!("{} is paired but not answering", candidate.kind.display_name());
        }
        let id = match mac {
            Some(mac) => ControllerId::from_mac(mac),
            None => ControllerId(format!("path-{:08x}", crc32fast::hash(candidate.path.as_bytes()))),
        };
        Ok(Self {
            id,
            kind: candidate.kind,
            transport: candidate.transport,
            path: candidate.path.clone(),
            device,
            driver: Driver { model },
        })
    }
}
