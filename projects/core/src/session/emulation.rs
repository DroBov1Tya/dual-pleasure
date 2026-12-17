//! A controller's mirror for games: a virtual Xbox 360 or DualShock 4 pad through
//! ViGEmBus, or a virtual wired DualSense through USB/IP, kept to what the settings want.

use std::time::{Duration, Instant};

use dp_protocol::controller::{ControllerKind, EmulationState, Transport};
use dp_protocol::settings::EmulationTarget;
use tokio::runtime::Handle;

use crate::emulation::usbip::{WiredPad, WiredState};
use crate::emulation::{BusSlot, VirtualPad};

const RETRY: Duration = Duration::from_secs(5);
/// Attaching runs a driver tool; failures are retried less eagerly.
const WIRED_RETRY: Duration = Duration::from_secs(15);

pub struct Emulation {
    kind: ControllerKind,
    transport: Transport,
    runtime: Handle,
    pad: Option<VirtualPad>,
    wired: Option<WiredPad>,
    /// What is set up now (or was last tried).
    current: EmulationTarget,
    state: EmulationState,
    retry_at: Option<Instant>,
}

impl Emulation {
    pub fn new(kind: ControllerKind, transport: Transport, runtime: Handle) -> Self {
        Self {
            kind,
            transport,
            runtime,
            pad: None,
            wired: None,
            current: EmulationTarget::Off,
            state: EmulationState::Off,
            retry_at: None,
        }
    }

    pub fn pad_mut(&mut self) -> Option<&mut VirtualPad> {
        self.pad.as_mut()
    }

    pub fn pad(&self) -> Option<&VirtualPad> {
        self.pad.as_ref()
    }

    pub fn wired(&self) -> Option<&WiredPad> {
        self.wired.as_ref()
    }

    pub fn state(&self) -> EmulationState {
        self.state.clone()
    }

    /// Sets up, swaps or tears down the mirror to match `wanted`.
    pub fn reconcile(&mut self, wanted: EmulationTarget, bus: &BusSlot) {
        if wanted == self.current {
            self.follow_wired();
            let failed = matches!(self.state, EmulationState::Failed(_));
            if !failed || self.retry_at.is_some_and(|t| Instant::now() < t) {
                return;
            }
        }
        self.pad = None;
        self.wired = None;
        self.current = wanted;
        self.retry_at = None;
        self.state = match wanted {
            EmulationTarget::Off => EmulationState::Off,
            EmulationTarget::DualSense => self.start_wired(),
            target => match bus.get().and_then(|bus| VirtualPad::plug(&bus, target)) {
                Ok(pad) => {
                    self.pad = Some(pad);
                    EmulationState::Active(target)
                }
                Err(err) => {
                    tracing::warn!(%err, ?target, "could not mirror the controller");
                    self.retry_at = Some(Instant::now() + RETRY);
                    EmulationState::Failed(err.to_string())
                }
            },
        };
    }

    fn start_wired(&mut self) -> EmulationState {
        let is_dualsense = matches!(self.kind, ControllerKind::DualSense | ControllerKind::DualSenseEdge);
        if !is_dualsense {
            return EmulationState::Failed("only a DualSense can be shown as a wired DualSense".into());
        }
        if self.transport != Transport::Bluetooth {
            return EmulationState::Failed("on a cable games already see the DualSense: choose \"No emulation\"".into());
        }
        match WiredPad::start(&self.runtime) {
            Ok(wired) => {
                self.wired = Some(wired);
                EmulationState::Starting(EmulationTarget::DualSense)
            }
            Err(why) => {
                self.retry_at = Some(Instant::now() + WIRED_RETRY);
                EmulationState::Failed(why)
            }
        }
    }

    /// Follows the virtual wired pad as it attaches, or fails to.
    fn follow_wired(&mut self) {
        let Some(wired) = &self.wired else { return };
        match wired.state() {
            WiredState::Attaching => {}
            WiredState::Attached(_) => self.state = EmulationState::Active(EmulationTarget::DualSense),
            WiredState::Failed(why) => {
                self.wired = None;
                self.retry_at = Some(Instant::now() + WIRED_RETRY);
                self.state = EmulationState::Failed(why);
            }
        }
    }
}
