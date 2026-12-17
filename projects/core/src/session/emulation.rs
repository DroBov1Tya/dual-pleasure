//! A controller's mirror for games: a virtual Xbox 360 pad, DualShock 4 or wired DualSense,
//! each a USB device served by our own USB/IP server, kept to what the settings want.

use std::time::{Duration, Instant};

use dp_protocol::controller::{Battery, ControllerKind, EmulationState, Transport};
use dp_protocol::input::InputState;
use dp_protocol::settings::{ControllerSettings, EmulationTarget};
use tokio::runtime::Handle;

use crate::device::dualsense::wired::usb_input_from_bluetooth;
use crate::emulation::usbip::{PadState, UsbipPad};
use crate::emulation::{GameFeedback, ds4_report, xbox_gamepad};

/// Attaching runs a driver tool; failures are retried, but not eagerly.
const RETRY: Duration = Duration::from_secs(15);

pub struct Emulation {
    kind: ControllerKind,
    transport: Transport,
    runtime: Handle,
    pad: Option<UsbipPad>,
    /// What is set up now (or was last tried).
    current: EmulationTarget,
    state: EmulationState,
    retry_at: Option<Instant>,
    started: Instant,
    frame: u8,
}

impl Emulation {
    pub fn new(kind: ControllerKind, transport: Transport, runtime: Handle) -> Self {
        Self {
            kind,
            transport,
            runtime,
            pad: None,
            current: EmulationTarget::Off,
            state: EmulationState::Off,
            retry_at: None,
            started: Instant::now(),
            frame: 0,
        }
    }

    /// The virtual pad, when one is set up.
    pub fn pad(&self) -> Option<&UsbipPad> {
        self.pad.as_ref()
    }

    pub fn state(&self) -> EmulationState {
        self.state.clone()
    }

    /// The usbip-win2 port of the virtual pad, once attached.
    pub fn virtual_port(&self) -> Option<u32> {
        match self.pad.as_ref()?.state() {
            PadState::Attached(port) => Some(port),
            _ => None,
        }
    }

    /// What the game sent to an Xbox 360 or DualShock 4 mirror.
    pub fn game_feedback(&self) -> GameFeedback {
        self.pad.as_ref().map(UsbipPad::feedback).unwrap_or_default()
    }

    /// Hands the mirror one input frame. `raw` is the report as read from the pad, which a
    /// wired DualSense passes on unchanged.
    pub fn submit(&mut self, input: &InputState, battery: Option<Battery>, raw: &[u8], settings: &ControllerSettings) {
        let Some(pad) = &self.pad else { return };
        match self.current {
            EmulationTarget::Xbox360 => pad.send_input(&xbox_gamepad(input, settings).to_report()),
            EmulationTarget::DualShock4 => {
                self.frame = self.frame.wrapping_add(1);
                let micros = self.started.elapsed().as_micros() as u64;
                let body = ds4_report(input, settings, battery, self.frame, ((micros * 3) / 16) as u16);
                let mut report = [0u8; 64];
                report[0] = 0x01;
                report[1..].copy_from_slice(&body);
                pad.send_input(&report);
            }
            EmulationTarget::DualSense => {
                if let Some(usb) = usb_input_from_bluetooth(raw) {
                    pad.send_input(&usb);
                }
            }
            EmulationTarget::Off => {}
        }
    }

    /// Sets up, swaps or tears down the mirror to match `wanted`.
    pub fn reconcile(&mut self, wanted: EmulationTarget) {
        if wanted == self.current {
            self.follow();
            let failed = matches!(self.state, EmulationState::Failed(_));
            if !failed || self.retry_at.is_some_and(|t| Instant::now() < t) {
                return;
            }
        }
        self.pad = None;
        self.current = wanted;
        self.retry_at = None;
        let started = match wanted {
            EmulationTarget::Off => {
                self.state = EmulationState::Off;
                return;
            }
            EmulationTarget::DualSense => match self.wired_dualsense_allowed() {
                Err(why) => Err(why),
                Ok(()) => UsbipPad::dualsense(&self.runtime),
            },
            EmulationTarget::Xbox360 => UsbipPad::xbox360(&self.runtime),
            EmulationTarget::DualShock4 => UsbipPad::dualshock4(&self.runtime),
        };
        self.state = match started {
            Ok(pad) => {
                self.pad = Some(pad);
                EmulationState::Starting(wanted)
            }
            Err(why) => {
                tracing::warn!(%why, ?wanted, "could not mirror the controller");
                self.retry_at = Some(Instant::now() + RETRY);
                EmulationState::Failed(why)
            }
        };
    }

    fn wired_dualsense_allowed(&self) -> Result<(), String> {
        if !matches!(self.kind, ControllerKind::DualSense | ControllerKind::DualSenseEdge) {
            return Err("only a DualSense can be shown as a wired DualSense".into());
        }
        if self.transport != Transport::Bluetooth {
            return Err("on a cable games already see the DualSense: choose \"No emulation\"".into());
        }
        Ok(())
    }

    /// Follows the virtual pad as it attaches, or fails to.
    fn follow(&mut self) {
        let Some(pad) = &self.pad else { return };
        match pad.state() {
            PadState::Attaching => {}
            PadState::Attached(_) => self.state = EmulationState::Active(self.current),
            PadState::Failed(why) => {
                self.pad = None;
                self.retry_at = Some(Instant::now() + RETRY);
                self.state = EmulationState::Failed(why);
            }
        }
    }
}
