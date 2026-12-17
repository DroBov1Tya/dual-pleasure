//! Haptics from sound. The DualSense's actuators are speakers for touch. Over USB its audio
//! output has four channels and channels 3 and 4 drive the left and right actuators; over
//! Bluetooth the same sound travels in output report 0x32. Games made for the pad drive them
//! themselves; for every other game we send the low end of what Windows plays, so
//! explosions and engines are felt in the hands.

pub mod dsp;
mod stream;

use std::sync::mpsc;
use std::time::{Duration, Instant};

use dp_protocol::controller::{ControllerKind, HapticsState, Transport};
use dp_protocol::settings::HapticsSettings;

pub use stream::output_devices;
use stream::{Sink, Source};

use crate::emulation::usbip::HapticsTap;

const RETRY: Duration = Duration::from_secs(5);
/// Bluetooth reports waiting for the controller's thread; more are dropped.
const BLUETOOTH_QUEUE: usize = 3;

/// One controller's haptics stream, started and stopped to match its settings.
pub struct Haptics {
    transport: Transport,
    running: Option<stream::Running>,
    /// Bluetooth reports to write, when the stream goes over Bluetooth.
    reports: Option<mpsc::Receiver<Vec<u8>>>,
    /// What a running stream was started with; a change restarts it.
    started_with: Option<(Option<String>, u16, bool)>,
    state: HapticsState,
    retry_at: Option<Instant>,
}

impl Haptics {
    pub fn new(transport: Transport) -> Self {
        Self { transport, running: None, reports: None, started_with: None, state: HapticsState::Off, retry_at: None }
    }

    /// Why this controller cannot take haptics from sound, if it cannot.
    pub fn unavailable(kind: ControllerKind) -> Option<&'static str> {
        match kind {
            ControllerKind::DualSense | ControllerKind::DualSenseEdge => None,
            _ => Some("only the DualSense has it"),
        }
    }

    /// `game` is the virtual wired pad's haptics, when one is running: then the game's own
    /// haptics are played, whatever the sound-to-haptics setting says.
    pub fn reconcile(&mut self, settings: &HapticsSettings, unavailable: Option<&str>, game: Option<&HapticsTap>) {
        let from_game = game.is_some() && self.transport == Transport::Bluetooth;
        if !settings.enabled && !from_game {
            self.stop(HapticsState::Off);
            return;
        }
        if let Some(why) = unavailable {
            self.stop(HapticsState::Unavailable(why.to_string()));
            return;
        }
        let gain = settings.gain.min(400) as f32 / 100.0;
        // Over Bluetooth the audio output plays no part.
        let device = if self.transport == Transport::Usb { settings.device.clone() } else { None };
        let key = (device.clone(), settings.cutoff_hz, from_game);
        if let Some(running) = &self.running {
            if let Some(why) = running.shared.failure() {
                self.stop(HapticsState::Failed(why));
                self.retry_at = Some(Instant::now() + RETRY);
                return;
            }
            if self.started_with.as_ref() == Some(&key) {
                running.shared.set_gain(gain);
                running.shared.set_focus(settings.impact_focus);
                return;
            }
            self.running = None;
            self.reports = None;
        }
        if self.retry_at.is_some_and(|t| Instant::now() < t) {
            return;
        }
        let cutoff = settings.cutoff_hz.clamp(40, 400) as f32;
        let (sink, reports) = match self.transport {
            Transport::Bluetooth => {
                let (tx, rx) = mpsc::sync_channel(BLUETOOTH_QUEUE);
                (Sink::Bluetooth(tx), Some(rx))
            }
            _ => (Sink::Usb(device), None),
        };
        let source = match game.filter(|_| from_game) {
            Some(tap) => Source::Game(tap.clone()),
            None => Source::Loopback,
        };
        match stream::start(source, sink, cutoff, gain, settings.impact_focus) {
            Ok(running) => {
                self.state = HapticsState::Active(running.target.clone());
                self.running = Some(running);
                self.reports = reports;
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

    pub(crate) fn stop(&mut self, state: HapticsState) {
        self.running = None;
        self.reports = None;
        self.started_with = None;
        self.state = state;
    }

    /// Bluetooth haptics reports ready to be written to the pad, oldest first.
    pub fn pending_reports(&self) -> impl Iterator<Item = Vec<u8>> + '_ {
        self.reports.iter().flat_map(|rx| rx.try_iter())
    }

    pub fn is_active(&self) -> bool {
        self.running.is_some()
    }

    pub fn state(&self) -> HapticsState {
        self.state.clone()
    }

    /// 0..=255, for the window's meter.
    pub fn bass_peaks(&self) -> Option<[u8; 2]> {
        let (_, _, from_game) = self.started_with.as_ref()?;
        if *from_game { return None; }
        Some(self.running.as_ref()?.shared.take_peaks())
    }

    pub fn level(&self) -> u8 {
        self.running.as_ref().map(|r| (r.shared.level() * 255.0) as u8).unwrap_or(0)
    }
}
