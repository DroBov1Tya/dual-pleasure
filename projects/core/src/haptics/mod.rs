//! Haptics from sound. The DualSense's actuators are speakers for touch: over USB its audio
//! output has four channels, and channels 3 and 4 drive the left and right actuators. Games
//! made for the pad write there themselves; for every other game we fill them with the low
//! end of what Windows plays, so explosions and engines are felt in the hands.
//!
//! Bluetooth carries haptics in a different report the pad needs special handling for;
//! that is not done yet, so this works over USB.

mod dsp;
mod stream;

use std::time::{Duration, Instant};

use dp_protocol::controller::{ControllerKind, HapticsState, Transport};
use dp_protocol::settings::HapticsSettings;

pub use stream::output_devices;

const RETRY: Duration = Duration::from_secs(5);

/// One controller's haptics stream, started and stopped to match its settings.
pub struct Haptics {
    running: Option<stream::Running>,
    /// What a running stream was started with; a change restarts it.
    started_with: Option<(Option<String>, u16)>,
    state: HapticsState,
    retry_at: Option<Instant>,
}

impl Default for Haptics {
    fn default() -> Self {
        Self { running: None, started_with: None, state: HapticsState::Off, retry_at: None }
    }
}

impl Haptics {
    /// Why this controller cannot take haptics from sound, if it cannot.
    pub fn unavailable(kind: ControllerKind, transport: Transport) -> Option<&'static str> {
        match (kind, transport) {
            (ControllerKind::DualSense | ControllerKind::DualSenseEdge, Transport::Usb) => None,
            (ControllerKind::DualSense | ControllerKind::DualSenseEdge, _) => {
                Some("по Bluetooth звук на контроллер пока не передаётся: подключите кабелем")
            }
            _ => Some("есть только у DualSense"),
        }
    }

    pub fn reconcile(&mut self, settings: &HapticsSettings, unavailable: Option<&str>) {
        if !settings.enabled {
            self.stop(HapticsState::Off);
            return;
        }
        if let Some(why) = unavailable {
            self.stop(HapticsState::Unavailable(why.to_string()));
            return;
        }
        let gain = settings.gain.min(400) as f32 / 100.0;
        let key = (settings.device.clone(), settings.cutoff_hz);
        if let Some(running) = &self.running {
            if let Some(why) = running.shared.failure() {
                self.stop(HapticsState::Failed(why));
                self.retry_at = Some(Instant::now() + RETRY);
                return;
            }
            if self.started_with.as_ref() == Some(&key) {
                running.shared.set_gain(gain);
                return;
            }
            self.running = None;
        }
        if self.retry_at.is_some_and(|t| Instant::now() < t) {
            return;
        }
        let cutoff = settings.cutoff_hz.clamp(40, 400) as f32;
        match stream::start(settings.device.clone(), cutoff, gain) {
            Ok(running) => {
                self.state = HapticsState::Active(running.device.clone());
                self.running = Some(running);
                self.started_with = Some(key);
                self.retry_at = None;
            }
            Err(why) => {
                tracing::warn!(%why, "haptics from sound did not start");
                self.state = HapticsState::Failed(why);
                self.retry_at = Some(Instant::now() + RETRY);
            }
        }
    }

    fn stop(&mut self, state: HapticsState) {
        self.running = None;
        self.started_with = None;
        self.state = state;
    }

    pub fn is_active(&self) -> bool {
        self.running.is_some()
    }

    pub fn state(&self) -> HapticsState {
        self.state.clone()
    }

    /// 0..=255, for the window's meter.
    pub fn level(&self) -> u8 {
        self.running.as_ref().map(|r| (r.shared.level() * 255.0) as u8).unwrap_or(0)
    }
}
