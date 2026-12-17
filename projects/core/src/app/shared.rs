//! What the engine's tasks share.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use dp_protocol::controller::{ControllerId, ControllerInfo};
use dp_protocol::settings::{AppSettings, ControllerSettings, EmulationTarget};
use tokio::sync::watch;
use tokio::task::JoinHandle;

use super::xbox::XboxSlots;
use crate::device::instance_id_from_path;
use crate::emulation::BusSlot;
use crate::platform::HidHide;
use crate::session::{SessionCommand, SessionHandle};
use crate::settings::Store;

pub struct Shared {
    /// The runtime the engine's tasks (and virtual pads' servers) run on.
    pub runtime: tokio::runtime::Handle,
    pub settings: Store,
    /// In connection order; the remote API addresses them by index.
    pub sessions: Mutex<Vec<SessionHandle>>,
    pub bus: Arc<BusSlot>,
    pub hidhide: HidHide,
    /// Controllers we hid from games, by the instance id HidHide knows them by.
    pub hidden: Mutex<HashMap<ControllerId, String>>,
    pub xbox: Mutex<XboxSlots>,
    pub controllers: watch::Sender<Vec<ControllerInfo>>,
    pub remote_port: Mutex<Option<u16>>,
    remote_task: Mutex<Option<JoinHandle<()>>>,
}

impl Shared {
    pub fn new(settings: Store, runtime: tokio::runtime::Handle) -> Self {
        Self {
            runtime,
            settings,
            sessions: Mutex::new(Vec::new()),
            bus: Arc::new(BusSlot::default()),
            hidhide: HidHide::detect(),
            hidden: Mutex::new(HashMap::new()),
            xbox: Mutex::new(XboxSlots::default()),
            controllers: watch::channel(Vec::new()).0,
            remote_port: Mutex::new(None),
            remote_task: Mutex::new(None),
        }
    }

    /// Stops the remote API and starts it again as `app` says.
    pub fn restart_remote(self: &Arc<Self>, app: &AppSettings) {
        if let Some(task) = self.remote_task.lock().expect("remote task").take() {
            task.abort();
        }
        *self.remote_port.lock().expect("remote port") = None;
        if !app.remote_api.enabled {
            return;
        }
        let port = app.remote_api.port;
        let shared = self.clone();
        let task = tokio::spawn(async move {
            *shared.remote_port.lock().expect("remote port") = Some(port);
            if let Err(err) = crate::remote::serve(shared.clone(), port).await {
                tracing::warn!(%err, "remote API stopped");
            }
            *shared.remote_port.lock().expect("remote port") = None;
        });
        *self.remote_task.lock().expect("remote task") = Some(task);
    }

    /// Hides or shows a controller to games, when HidHide is there.
    pub async fn apply_hiding(self: &Arc<Self>, id: ControllerId, path: String, hide: bool) {
        if !self.hidhide.is_available() {
            return;
        }
        let instance = instance_id_from_path(&path);
        let was_hidden = self.hidden.lock().expect("hidden").contains_key(&id);
        if was_hidden == hide {
            return;
        }
        let shared = self.clone();
        let result = tokio::task::spawn_blocking({
            let instance = instance.clone();
            move || shared.hidhide.set_hidden(&instance, hide)
        })
        .await;
        match result {
            Ok(Ok(())) => {
                let mut hidden = self.hidden.lock().expect("hidden");
                if hide {
                    hidden.insert(id, instance);
                } else {
                    hidden.remove(&id);
                }
            }
            Ok(Err(err)) => tracing::warn!(%err, %id, "could not change hiding"),
            Err(err) => tracing::warn!(%err, "hiding task failed"),
        }
    }

    pub fn shutdown(&self) {
        for session in self.sessions.lock().expect("sessions").iter() {
            let _ = session.commands.send(SessionCommand::Stop);
        }
        let hidden: Vec<_> = self.hidden.lock().expect("hidden").drain().collect();
        for (id, instance) in hidden {
            if let Err(err) = self.hidhide.set_hidden(&instance, false) {
                tracing::warn!(%err, %id, "could not show a controller to games again");
            }
        }
        // Give the controller threads a moment to unplug their mirrors.
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// Whether a controller should be hidden from games: when asked, and always when a virtual
/// wired DualSense stands in for it, or games would see the pad twice.
pub fn wants_hidden(settings: &ControllerSettings) -> bool {
    settings.hide_from_games || settings.emulation == EmulationTarget::DualSense
}
