//! The loop of one controller's thread.

use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use dp_protocol::controller::{ControllerInfo, EmulationState, HapticsState, Telemetry};
use dp_protocol::feedback::Rumble;
use dp_protocol::input::Buttons;
use dp_protocol::settings::{ControllerSettings, EmulationTarget};
use tokio::sync::watch;

use super::command::{RemotePatch, SessionCommand};
use super::feedback::{self, RemoteState};
use crate::device::{Command, Frame, Opened};
use crate::emulation::{BusSlot, VirtualPad};
use crate::haptics::Haptics;

/// How long a read waits for a report before the loop looks at its commands.
const READ_TIMEOUT_MS: i32 = 10;
/// The shortest gap between two output reports.
const MIN_WRITE_GAP: Duration = Duration::from_millis(4);
/// Output is re-sent this often even unchanged, in case another program took the pad over.
const REFRESH: Duration = Duration::from_secs(2);
const TELEMETRY_GAP: Duration = Duration::from_millis(16);
const EMULATION_RETRY: Duration = Duration::from_secs(5);
/// A pad that sends nothing this long is gone: Windows keeps a switched-off Bluetooth pad
/// listed, and reading it just times out.
const SILENCE: Duration = Duration::from_secs(3);
/// What mods set lapses this long after their last packet, as in DSX.
const REMOTE_LAPSE: Duration = Duration::from_secs(60);

pub struct Channels {
    pub settings: watch::Receiver<ControllerSettings>,
    pub commands: mpsc::Receiver<SessionCommand>,
    pub info: watch::Sender<ControllerInfo>,
    pub telemetry: watch::Sender<Telemetry>,
}

pub fn initial_info(opened: &Opened) -> ControllerInfo {
    ControllerInfo {
        id: opened.id.clone(),
        kind: opened.kind,
        transport: opened.transport,
        battery: None,
        emulation: EmulationState::Off,
        player: None,
        hidden: false,
        haptics: HapticsState::Off,
    }
}

/// A timed rumble that lays over the game's.
struct TimedRumble {
    rumble: Rumble,
    until: Instant,
}

struct Emulation {
    pad: Option<VirtualPad>,
    state: EmulationState,
    failed_at: Option<Instant>,
}

impl Emulation {
    /// Plugs, swaps or unplugs the mirror to match `wanted`.
    fn reconcile(&mut self, wanted: EmulationTarget, bus: &BusSlot) {
        if self.pad.as_ref().map(VirtualPad::kind) == Some(wanted) {
            return;
        }
        if wanted == EmulationTarget::Off {
            self.pad = None;
            self.state = EmulationState::Off;
            return;
        }
        if self.pad.is_none()
            && let Some(at) = self.failed_at
            && at.elapsed() < EMULATION_RETRY
            && matches!(self.state, EmulationState::Failed(_))
        {
            return;
        }
        self.pad = None;
        match bus.get().and_then(|bus| VirtualPad::plug(&bus, wanted)) {
            Ok(pad) => {
                self.pad = Some(pad);
                self.state = EmulationState::Active(wanted);
                self.failed_at = None;
            }
            Err(err) => {
                tracing::warn!(%err, ?wanted, "could not mirror the controller");
                self.state = EmulationState::Failed(err.to_string());
                self.failed_at = Some(Instant::now());
            }
        }
    }
}

pub fn run(mut opened: Opened, mut ch: Channels, bus: Arc<BusSlot>) {
    let id = opened.id.clone();
    tracing::info!(%id, kind = ?opened.kind, transport = ?opened.transport, "controller connected");
    let started = Instant::now();
    let mut settings = ch.settings.borrow_and_update().clone();
    let mut emulation = Emulation { pad: None, state: EmulationState::Off, failed_at: None };
    emulation.reconcile(settings.emulation, &bus);
    let haptics_unavailable = Haptics::unavailable(opened.kind);
    let mut haptics = Haptics::new(opened.transport);

    let mut buf = [0u8; 128];
    let mut frame = Frame::default();
    let mut remote = RemoteState::default();
    let mut test: Option<TimedRumble> = None;
    let mut remote_rumble: Option<TimedRumble> = None;
    let mut remote_at: Option<Instant> = None;
    let mut mic_on = false;
    let mut last_command: Option<Command> = None;
    let mut last_write = Instant::now() - REFRESH;
    let mut last_telemetry = Instant::now();
    let mut reports = 0u32;
    let mut rate_window = Instant::now();
    let mut report_rate = 0u32;
    let mut emulation_error_logged = false;
    let mut last_report = Instant::now();

    loop {
        // Read one report, if one comes.
        match opened.device.read_timeout(&mut buf, READ_TIMEOUT_MS) {
            Ok(0) => {}
            Ok(n) => {
                last_report = Instant::now();
                if let Some(next) = opened.driver.parse(&buf[..n]) {
                    let pressed_now = next.input.buttons.contains(Buttons::MUTE);
                    let pressed_before = frame.input.buttons.contains(Buttons::MUTE);
                    if pressed_now && !pressed_before {
                        mic_on = !mic_on;
                    }
                    frame = next;
                    reports += 1;
                    if let Some(pad) = &mut emulation.pad {
                        match pad.submit(&frame.input, &settings, frame.battery) {
                            Ok(()) => emulation_error_logged = false,
                            Err(err) if !emulation_error_logged => {
                                tracing::warn!(%id, %err, "virtual pad refused a report");
                                emulation_error_logged = true;
                            }
                            Err(_) => {}
                        }
                    }
                }
            }
            Err(err) => {
                tracing::info!(%id, %err, "controller disconnected");
                break;
            }
        }

        if last_report.elapsed() >= SILENCE {
            tracing::info!(%id, "controller went silent; treating it as disconnected");
            break;
        }

        // Settings and commands.
        if ch.settings.has_changed().unwrap_or(false) {
            settings = ch.settings.borrow_and_update().clone();
        }
        let mut stop = false;
        while let Ok(command) = ch.commands.try_recv() {
            match command {
                SessionCommand::TestRumble { rumble, duration } => {
                    test = Some(TimedRumble { rumble, until: Instant::now() + duration });
                }
                SessionCommand::Remote(patch) => {
                    apply_patch(&mut remote, &mut remote_rumble, patch);
                    remote_at = Some(Instant::now());
                }
                SessionCommand::RemoteReset => {
                    remote = RemoteState::default();
                    remote_rumble = None;
                }
                SessionCommand::Stop => stop = true,
            }
        }
        if stop {
            break;
        }
        if remote_at.is_some_and(|t| t.elapsed() >= REMOTE_LAPSE) {
            remote = RemoteState::default();
            remote_at = None;
        }
        emulation.reconcile(settings.emulation, &bus);
        haptics.reconcile(&settings.haptics, haptics_unavailable);

        // Feedback.
        let now = Instant::now();
        let extra = [&test, &remote_rumble]
            .into_iter()
            .flatten()
            .filter(|t| t.until > now)
            .fold(Rumble::OFF, |acc, t| acc.max(t.rumble));
        let player = emulation.pad.as_mut().and_then(VirtualPad::player);
        let game = emulation.pad.as_ref().map(VirtualPad::feedback).unwrap_or_default();
        let (command, state) = feedback::compose(&feedback::Inputs {
            settings: &settings,
            game,
            extra_rumble: extra,
            remote: &remote,
            battery: frame.battery,
            player,
            mic_on,
            now_ms: started.elapsed().as_millis() as u64,
            audio_haptics: haptics.is_active().then(|| haptics.level()),
        });
        let feedback_state = state;

        // Bluetooth haptics go out as soon as they are ready, between ordinary reports.
        let mut lost = false;
        for report in haptics.pending_reports() {
            if let Err(err) = opened.device.write(&report) {
                tracing::info!(%id, %err, "controller stopped taking haptics");
                lost = true;
                break;
            }
        }
        if lost {
            break;
        }

        let changed = last_command.as_ref() != Some(&command);
        let since = last_write.elapsed();
        if (changed && since >= MIN_WRITE_GAP) || since >= REFRESH {
            let report = opened.driver.encode(&command);
            if let Err(err) = opened.device.write(&report) {
                tracing::info!(%id, %err, "controller stopped taking output");
                break;
            }
            last_write = Instant::now();
            last_command = Some(command);
        }

        // What clients see.
        if rate_window.elapsed() >= Duration::from_secs(1) {
            report_rate = reports;
            reports = 0;
            rate_window = Instant::now();
        }
        if last_telemetry.elapsed() >= TELEMETRY_GAP {
            last_telemetry = Instant::now();
            ch.telemetry.send_replace(Telemetry {
                input: frame.input,
                feedback: feedback_state.clone(),
                report_rate,
            });
        }
        ch.info.send_if_modified(|info| {
            let next_battery = frame.battery;
            let next_haptics = haptics.state();
            let changed = info.battery != next_battery
                || info.emulation != emulation.state
                || info.player != player
                || info.haptics != next_haptics;
            info.haptics = next_haptics;
            info.battery = next_battery;
            info.emulation = emulation.state.clone();
            info.player = player;
            changed
        });
    }
    // Dropping the pad unplugs the mirror; dropping the senders tells the engine we are gone.
    drop(haptics);
    drop(emulation);
    tracing::info!(%id, "controller session ended");
}

fn apply_patch(remote: &mut RemoteState, rumble: &mut Option<TimedRumble>, patch: RemotePatch) {
    if let Some(e) = patch.left_trigger {
        remote.left_trigger = Some(e);
    }
    if let Some(e) = patch.right_trigger {
        remote.right_trigger = Some(e);
    }
    if let Some(c) = patch.light {
        remote.light = Some(c);
    }
    if let Some(m) = patch.player_leds {
        remote.player_leds = Some(m);
    }
    if let Some(m) = patch.mic_led {
        remote.mic_led = Some(m);
    }
    if let Some((r, d)) = patch.rumble {
        *rumble = Some(TimedRumble { rumble: r, until: Instant::now() + d });
    }
}
