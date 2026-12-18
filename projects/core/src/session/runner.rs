//! The loop of one controller's thread.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use dp_protocol::controller::{ControllerInfo, EmulationState, HapticsState, Telemetry};
use dp_protocol::feedback::Rumble;
use dp_protocol::input::Buttons;
use dp_protocol::settings::ControllerSettings;
use tokio::runtime::Handle;
use tokio::sync::watch;

use super::command::{RemotePatch, SessionCommand};
use super::feedback::{self, RemoteState};
use super::emulation::Emulation;
use crate::device::dualsense::{WiredFeedback, wired::common_from_usb_output};
use crate::device::{Command, Frame, Opened};
use crate::emulation::usbip::ToPad;
use crate::haptics::Haptics;

/// How long a read waits for a report before the loop looks at its commands.
const READ_TIMEOUT_MS: i32 = 10;
/// The shortest gap between two output reports.
const MIN_WRITE_GAP: Duration = Duration::from_millis(4);
/// Output is re-sent this often even unchanged, in case another program took the pad over.
const REFRESH: Duration = Duration::from_secs(2);
const TELEMETRY_GAP: Duration = Duration::from_millis(16);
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
        hiding_problem: None,
        haptics: HapticsState::Off,
        details: opened.details.clone(),
    }
}

/// A timed rumble that lays over the game's.
struct TimedRumble {
    rumble: Rumble,
    until: Instant,
}

pub fn run(mut opened: Opened, mut ch: Channels, runtime: Handle) {
    let id = opened.id.clone();
    tracing::info!(%id, kind = ?opened.kind, transport = ?opened.transport, "controller connected");
    let started = Instant::now();
    let mut settings = ch.settings.borrow_and_update().clone();
    let mut emulation = Emulation::new(opened.kind, opened.transport, runtime);
    emulation.reconcile(settings.emulation);
    // Once a game writes to the virtual wired pad, the pad's output is the game's.
    let mut wired = WiredFeedback::default();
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
                    emulation.submit(&frame.input, frame.battery, &buf[..n], &settings);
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
        emulation.reconcile(settings.emulation);
        let game_haptics = emulation.pad().and_then(|p| p.tap());
        let native = matches!(emulation.state(), EmulationState::Native);
        if native {
            // The game opens the real four-channel audio device itself. Do not mix
            // Windows loopback or periodically overwrite the game's HID output.
            haptics.stop(HapticsState::Off);
            if last_command.take().is_some() {
                if let Err(err) = opened.device.write(&crate::device::dualsense::release_usb()) {
                    tracing::warn!(%id, %err, "could not release controller effects");
                }
            }
            test = None;
            remote = RemoteState::default();
            remote_rumble = None;
        } else {
            haptics.reconcile(&settings.haptics, haptics_unavailable, game_haptics.as_ref());
        }

        // What games asked of the virtual wired pad.
        let mut lost = false;
        if let Some(requests) = emulation.pad().and_then(|p| p.requests()) {
            for request in requests {
                match request {
                    ToPad::Output(report) => {
                        let Some(common) = common_from_usb_output(&report) else { continue };
                        if let Some(bt) = opened.driver.forward_wired_output(wired.game(common)) {
                            if let Err(err) = opened.device.write(&bt) {
                                tracing::info!(%id, %err, "controller stopped taking output");
                                lost = true;
                                break;
                            }
                        }
                    }
                    ToPad::Feature(request) => {
                        let mut buf = vec![0u8; request.len.max(2)];
                        buf[0] = request.id;
                        let answer = opened.device.get_feature_report(&mut buf).ok().map(|n| {
                            buf.truncate(n);
                            buf
                        });
                        let _ = request.reply.send(answer);
                    }
                }
            }
        } else if wired.owns_output() {
            last_command = None;
            detach_wired(&mut opened, &mut wired);
        }
        if lost {
            break;
        }

        // Feedback.
        let now = Instant::now();
        let extra = [&test, &remote_rumble]
            .into_iter()
            .flatten()
            .filter(|t| t.until > now)
            .fold(Rumble::OFF, |acc, t| acc.max(t.rumble));
        if let Some(report) = wired.update(extra).and_then(|c| opened.driver.forward_wired_output(c)) {
            if let Err(err) = opened.device.write(&report) {
                tracing::info!(%id, %err, "controller stopped taking motor tests");
                break;
            }
        }
        let game = emulation.game_feedback();
        let player = game.player;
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
        let feedback_state = if native { Default::default() } else { state };

        // Bluetooth haptics go out as soon as they are ready, between ordinary reports.
        let mut lost = false;
        for report in haptics.pending_reports() {
            // Drain audio during a test so it cannot interrupt the motors or replay later.
            if game_haptics.is_some() && !extra.is_off() {
                continue;
            }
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
        if !native && !wired.owns_output() && ((changed && since >= MIN_WRITE_GAP) || since >= REFRESH) {
            let report = opened.driver.encode(&command);
            if report.is_empty() {
                // A pad we cannot send feedback to.
                last_write = Instant::now();
                last_command = Some(command);
            } else {
                if let Err(err) = opened.device.write(&report) {
                    tracing::info!(%id, %err, "controller stopped taking output");
                    break;
                }
                last_write = Instant::now();
                last_command = Some(command);
            }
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
                xbox: emulation.xbox,
                bass_peaks: haptics.bass_peaks(),
                feedback: feedback_state.clone(),
                report_rate,
            });
        }
        ch.info.send_if_modified(|info| {
            let next_battery = frame.battery;
            let next_haptics = haptics.state();
            let next_layout = opened.driver.layout();
            let next_port = emulation.virtual_port();
            let details_changed = info.details.layout != next_layout || info.details.virtual_port != next_port;
            info.details.layout = next_layout;
            info.details.virtual_port = next_port;
            let changed = info.battery != next_battery
                || info.emulation != emulation.state()
                || info.player != player
                || info.haptics != next_haptics
                || details_changed;
            info.haptics = next_haptics;
            info.battery = next_battery;
            info.emulation = emulation.state();
            info.player = player;
            changed
        });
    }
    detach_wired(&mut opened, &mut wired);
    // Dropping the pad unplugs the mirror; dropping the senders tells the engine we are gone.
    drop(haptics);
    drop(emulation);
    tracing::info!(%id, "controller session ended");
}

fn detach_wired(opened: &mut Opened, wired: &mut WiredFeedback) {
    if let Some(report) = wired.detach().and_then(|c| opened.driver.forward_wired_output(c)) {
        let _ = opened.device.write(&report);
    }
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
