//! A physical controller's mirror: plugged as the chosen kind of virtual pad, fed every input
//! frame, and listened to for what the game sends back.

use std::sync::Arc;
use std::time::{Duration, Instant};

use dp_protocol::controller::Battery;
use dp_protocol::feedback::{Color, Rumble};
use dp_protocol::input::InputState;
use dp_protocol::settings::{ControllerSettings, EmulationTarget};
use tokio::sync::watch;

use super::bus::{Bus, BusError, Target, TargetKind};
use super::mapping::{ds4_report, xbox_gamepad};

/// What the game last asked of the virtual pad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GameFeedback {
    pub rumble: Rumble,
    /// Only a DualShock 4 mirror carries a light bar colour.
    pub light: Option<Color>,
}

pub struct VirtualPad {
    target: Target,
    kind: EmulationTarget,
    feedback: watch::Receiver<GameFeedback>,
    started: Instant,
    frame: u8,
    player: Option<u32>,
    player_checked: Option<Instant>,
}

impl VirtualPad {
    pub fn plug(bus: &Arc<Bus>, kind: EmulationTarget) -> Result<Self, BusError> {
        let target_kind = match kind {
            EmulationTarget::Xbox360 => TargetKind::Xbox360,
            EmulationTarget::DualShock4 => TargetKind::DualShock4,
            EmulationTarget::Off => return Err(BusError::Unsupported),
        };
        let (tx, feedback) = watch::channel(GameFeedback::default());
        let target = Target::plug(bus, target_kind, move |n| {
            tx.send_replace(GameFeedback {
                rumble: Rumble { large: n.large_motor, small: n.small_motor },
                light: n.light,
            });
        })?;
        Ok(Self { target, kind, feedback, started: Instant::now(), frame: 0, player: None, player_checked: None })
    }

    pub fn kind(&self) -> EmulationTarget {
        self.kind
    }

    pub fn submit(
        &mut self,
        input: &InputState,
        settings: &ControllerSettings,
        battery: Option<Battery>,
    ) -> Result<(), BusError> {
        match self.kind {
            EmulationTarget::DualShock4 => {
                self.frame = self.frame.wrapping_add(1);
                let micros = self.started.elapsed().as_micros() as u64;
                let timestamp = ((micros * 3) / 16) as u16;
                let report = ds4_report(input, settings, battery, self.frame, timestamp);
                self.target.submit_ds4(&report)
            }
            _ => self.target.submit_xbox(&xbox_gamepad(input, settings)),
        }
    }

    pub fn feedback(&self) -> GameFeedback {
        *self.feedback.borrow()
    }

    /// The XInput slot games see the mirror in. Asked of the bus at most once a second.
    pub fn player(&mut self) -> Option<u32> {
        let due = self.player_checked.is_none_or(|t| t.elapsed() >= Duration::from_secs(1));
        if due {
            self.player_checked = Some(Instant::now());
            self.player = self.target.user_index();
        }
        self.player
    }
}
