//! One connected PlayStation controller at work: a thread that reads its reports, feeds its
//! virtual pad, and writes its feedback, steered by settings and commands.

mod command;
mod emulation;
mod feedback;
mod runner;

use std::sync::Arc;
use std::sync::mpsc;

use dp_protocol::controller::{ControllerId, ControllerInfo, Telemetry};
use dp_protocol::settings::ControllerSettings;
use tokio::runtime::Handle;
use tokio::sync::watch;

use crate::device::Opened;
use crate::emulation::BusSlot;

pub use command::{RemotePatch, SessionCommand};

/// The engine's side of a running session.
pub struct SessionHandle {
    pub id: ControllerId,
    pub path: String,
    pub info: watch::Receiver<ControllerInfo>,
    pub telemetry: watch::Receiver<Telemetry>,
    pub settings: watch::Sender<ControllerSettings>,
    pub commands: mpsc::Sender<SessionCommand>,
}

impl SessionHandle {
    /// The session's thread has ended: the controller is gone.
    pub fn is_finished(&self) -> bool {
        self.info.has_changed().is_err()
    }
}

pub fn spawn(opened: Opened, settings: ControllerSettings, bus: Arc<BusSlot>, runtime: Handle) -> SessionHandle {
    let id = opened.id.clone();
    let path = opened.path.clone();
    let (settings_tx, settings_rx) = watch::channel(settings);
    let (commands_tx, commands_rx) = mpsc::channel();
    let (info_tx, info_rx) = watch::channel(runner::initial_info(&opened));
    let (telemetry_tx, telemetry_rx) = watch::channel(Telemetry::default());

    let name = format!("pad-{}", opened.id);
    let channels = runner::Channels {
        settings: settings_rx,
        commands: commands_rx,
        info: info_tx,
        telemetry: telemetry_tx,
    };
    std::thread::Builder::new()
        .name(name)
        .spawn(move || runner::run(opened, channels, bus, runtime))
        .expect("spawning a controller thread");

    SessionHandle {
        id,
        path,
        info: info_rx,
        telemetry: telemetry_rx,
        settings: settings_tx,
        commands: commands_tx,
    }
}
