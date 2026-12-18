//! The engine and its front door: what clients call.

mod discovery;
mod roster;
mod shared;
mod xbox;

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use dp_protocol::controller::{ControllerId, ControllerInfo, Telemetry};
use dp_protocol::feedback::Rumble;
use dp_protocol::settings::{AppSettings, ControllerSettings, Settings};
use dp_protocol::system::SystemStatus;
use tokio::sync::watch;

use crate::session::SessionCommand;
use crate::settings::Store;

pub(crate) use shared::Shared;

/// The running engine. Cheap to clone; every clone is the same engine.
#[derive(Clone)]
pub struct Engine {
    shared: Arc<Shared>,
}

impl Engine {
    /// Starts finding and driving controllers. Call from inside a Tokio runtime.
    pub fn start(config: std::path::PathBuf) -> Result<Self> {
        let store = Store::load(config.join("DualPleasure").join("settings.json"));
        let shared = Arc::new(Shared::new(store, tokio::runtime::Handle::current()));
        tracing::info!(settings = %shared.settings.path().display(), "engine starting");

        discovery::spawn(shared.clone());
        roster::spawn(shared.clone());
        xbox::spawn(shared.clone());
        shared.restart_remote(&shared.settings.snapshot().app);
        Ok(Self { shared })
    }

    /// Every connected controller; changes whenever one connects, leaves or changes state.
    pub fn controllers(&self) -> watch::Receiver<Vec<ControllerInfo>> {
        self.shared.controllers.subscribe()
    }

    /// A live look at one controller's input and feedback.
    pub fn telemetry(&self, id: &ControllerId) -> Option<Telemetry> {
        if let Some(t) = xbox::telemetry(&self.shared, id) {
            return Some(t);
        }
        let sessions = self.shared.sessions.lock().expect("sessions");
        sessions.iter().find(|s| &s.id == id).map(|s| s.telemetry.borrow().clone())
    }

    pub fn settings(&self) -> Settings {
        self.shared.settings.snapshot()
    }

    pub fn controller_settings(&self, id: &ControllerId) -> ControllerSettings {
        self.shared.settings.controller(id)
    }

    pub async fn set_controller_settings(&self, id: ControllerId, settings: ControllerSettings) -> Result<()> {
        let _edit = self.shared.edits.lock().await;
        let shared = self.shared.clone();
        shared.settings.set_controller(id.clone(), settings.clone()).await?;
        tokio::task::spawn_blocking(move || {
            let mut routing = shared.routing.lock().expect("routing");
            if routing.stopped {
                return;
            }
            let session = shared
                .sessions
                .lock()
                .expect("sessions")
                .iter()
                .find(|s| s.id == id && !s.is_finished())
                .map(|s| (s.path.clone(), s.settings.clone(), s.info.borrow().transport));
            if let Some((path, tx, transport)) = session {
                let previous = tx.borrow().clone();
                if previous.emulation != settings.emulation || previous.hide_from_games != settings.hide_from_games {
                    shared.apply_hiding(&mut routing, &id, &path, &settings, transport);
                }
                tx.send_replace(settings);
            }
        })
        .await?;
        Ok(())
    }

    pub async fn set_app_settings(&self, app: AppSettings) -> Result<()> {
        let _edit = self.shared.edits.lock().await;
        let before = self.shared.settings.snapshot().app;
        self.shared.settings.set_app(app.clone()).await?;
        if before.remote_api != app.remote_api {
            self.shared.restart_remote(&app);
        }
        Ok(())
    }

    /// Rumbles one controller for `duration`, over whatever the game asks.
    pub fn test_rumble(&self, id: &ControllerId, rumble: Rumble, duration: Duration) -> Result<()> {
        if xbox::test_rumble(&self.shared, id, rumble, duration) {
            return Ok(());
        }
        let sessions = self.shared.sessions.lock().expect("sessions");
        let Some(session) = sessions.iter().find(|s| &s.id == id) else { bail!("no controller {id}") };
        session
            .commands
            .send(SessionCommand::TestRumble { rumble, duration })
            .context("the controller has just disconnected")
    }

    /// Every audio output by name, for choosing where haptics from sound go. Blocking.
    pub fn audio_outputs(&self) -> Vec<String> {
        crate::haptics::output_devices()
    }

    pub fn system_status(&self) -> SystemStatus {
        SystemStatus {
            hidhide: self.shared.hidhide.status(),
            usbip: crate::emulation::usbip::driver_state(),
            remote_api_port: *self.shared.remote_port.lock().expect("remote port"),
            settings_path: self.shared.settings.path().display().to_string(),
        }
    }

    /// Stops every controller, unplugs every mirror and shows hidden pads to games again.
    pub fn shutdown(&self) {
        self.shared.shutdown();
    }
}
