//! A controller's mirror for games: a virtual Xbox 360 pad, DualShock 4 or wired DualSense,
//! each a USB device served by our own USB/IP server, kept to what the settings want.

use std::time::{Duration, Instant};

use dp_protocol::controller::{Battery, ControllerKind, EmulationState, Transport, XboxTrace};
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
    pub xbox: Option<XboxTrace>,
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
            xbox: None,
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
            EmulationTarget::Xbox360 => {
                let report = xbox_gamepad(input, settings).to_report();
                pad.send_input(&report);
                if matches!(self.state, EmulationState::Active(_)) {
                    record_xbox(self.xbox.get_or_insert_default(), &report);
                }
            }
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
            EmulationTarget::Off | EmulationTarget::NativeUsb => {}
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
        self.xbox = None;
        self.pad = None;
        self.current = wanted;
        self.retry_at = None;
        let started = match wanted {
            EmulationTarget::NativeUsb => {
                self.state = if self.transport == Transport::Usb && self.kind.has_adaptive_triggers() {
                    EmulationState::Native
                } else {
                    EmulationState::Failed("Connect a DualSense or DualSense Edge by USB for native speaker effects.".into())
                };
                return;
            }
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
                self.xbox = None;
                self.pad = None;
                self.retry_at = Some(Instant::now() + RETRY);
                self.state = EmulationState::Failed(why);
            }
        }
    }
}

/// Inspect the serialized XUSB payload, including brief motion between UI frames.
fn record_xbox(trace: &mut XboxTrace, report: &[u8; 20]) {
    let lt = report[4];
    if trace.lt == 0 && lt > 0 {
        *trace = XboxTrace::default();
    }
    trace.lt = lt;
    trace.rx = i16::from_le_bytes([report[10], report[11]]);
    trace.ry = i16::from_le_bytes([report[12], report[13]]);
    if lt > 0 {
        trace.samples = trace.samples.saturating_add(1);
        trace.peak_rx = trace.peak_rx.max(trace.rx.unsigned_abs());
        trace.peak_ry = trace.peak_ry.max(trace.ry.unsigned_abs());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn native_speaker_never_attaches_a_mirror() {
        for kind in [ControllerKind::DualSense, ControllerKind::DualSenseEdge] {
            let mut session = Emulation::new(kind, Transport::Usb, Handle::current());
            session.reconcile(EmulationTarget::NativeUsb);
            assert_eq!(session.state(), EmulationState::Native);
            assert!(session.pad().is_none());
            session.reconcile(EmulationTarget::Off);
            assert_eq!(session.state(), EmulationState::Off);
        }
        let mut wireless = Emulation::new(ControllerKind::DualSense, Transport::Bluetooth, Handle::current());
        wireless.reconcile(EmulationTarget::NativeUsb);
        assert!(matches!(wireless.state(), EmulationState::Failed(_)));
    }

    #[test]
    fn peaks_survive_release_and_reset_on_the_next_pull() {
        let mut trace = XboxTrace::default();
        let mut report = [0; 20];
        report[4] = 100;
        report[11] = 128;
        record_xbox(&mut trace, &report);
        report[11] = 0;
        record_xbox(&mut trace, &report);
        record_xbox(&mut trace, &[0; 20]);
        assert_eq!((trace.samples, trace.peak_rx, trace.peak_ry), (2, 32768, 0));
        record_xbox(&mut trace, &report);
        assert_eq!((trace.samples, trace.peak_rx), (1, 0));
    }
}
