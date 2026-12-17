//! What the engine's tasks share.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use dp_protocol::controller::{ControllerId, ControllerInfo, Transport};
use dp_protocol::settings::{AppSettings, ControllerSettings, EmulationTarget};
use tokio::sync::watch;
use tokio::task::JoinHandle;

use super::xbox::XboxSlots;
use crate::device::instance_id_from_path;
use crate::platform::HidHide;
use crate::session::{SessionCommand, SessionHandle};
use crate::settings::Store;

#[derive(Default)]
pub struct Routing {
    owned: HashSet<String>,
    pub stopped: bool,
}

pub struct Shared {
    pub routing: Mutex<Routing>,
    pub edits: tokio::sync::Mutex<()>,
    /// The runtime the engine's tasks (and virtual pads' servers) run on.
    pub runtime: tokio::runtime::Handle,
    pub settings: Store,
    /// In connection order; the remote API addresses them by index.
    pub sessions: Mutex<Vec<SessionHandle>>,
    pub hidhide: HidHide,
    /// Controllers we hid from games, by the instance id HidHide knows them by.
    pub hidden: Mutex<HashMap<ControllerId, String>>,
    /// Controllers that should be hidden but could not be, and why.
    pub hiding_problems: Mutex<HashMap<ControllerId, String>>,
    pub xbox: Mutex<XboxSlots>,
    pub controllers: watch::Sender<Vec<ControllerInfo>>,
    pub remote_port: Mutex<Option<u16>>,
    remote_task: Mutex<Option<JoinHandle<()>>>,
}

impl Shared {
    pub fn new(settings: Store, runtime: tokio::runtime::Handle) -> Self {
        Self {
            runtime,
            routing: Mutex::default(),
            edits: tokio::sync::Mutex::new(()),
            settings,
            sessions: Mutex::new(Vec::new()),
            hidhide: HidHide::detect(),
            hidden: Mutex::new(HashMap::new()),
            hiding_problems: Mutex::new(HashMap::new()),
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

    /// Called only on blocking workers, before publishing a new emulation target.
    pub fn apply_hiding(
        &self,
        routing: &mut Routing,
        id: &ControllerId,
        path: &str,
        settings: &ControllerSettings,
        transport: Transport,
    ) {
        if !cfg!(windows) {
            return;
        }
        // Keep native input available if Windows cannot attach a mirror at all.
        let hide = wants_hidden(settings, transport)
            && (settings.hide_from_games || matches!(crate::emulation::usbip::driver_state(), dp_protocol::system::DriverState::Ready));
        let instance = instance_id_from_path(path);
        let previous = self.hidden.lock().expect("hidden").remove(id);
        let result = (|| -> anyhow::Result<()> {
            if let Some(old) = previous.filter(|old| (!hide || old != &instance) && routing.owned.contains(old)) {
                if let Err(err) = self.hidhide.unhide(&old) {
                    self.hidden.lock().expect("hidden").insert(id.clone(), old);
                    return Err(err);
                }
                routing.owned.remove(&old);
            }
            if hide {
                self.hidhide.hide(&instance, &mut routing.owned)?;
                self.hidden.lock().expect("hidden").insert(id.clone(), instance);
            } else if settings.emulation == EmulationTarget::NativeUsb {
                self.hidhide.check_native_access(&instance)?;
            }
            Ok(())
        })();
        let mut problems = self.hiding_problems.lock().expect("hiding problems");
        match result {
            Ok(()) => {
                problems.remove(id);
            }
            Err(err) => {
                tracing::warn!(%err, %id, "could not change hiding");
                problems.insert(id.clone(), format!("{err:#}"));
            }
        }
    }

    pub fn shutdown(&self) {
        let mut routing = self.routing.lock().expect("routing");
        routing.stopped = true;
        for session in self.sessions.lock().expect("sessions").iter() {
            let _ = session.commands.send(SessionCommand::Stop);
        }
        for instance in routing.owned.drain() {
            if let Err(err) = self.hidhide.unhide(&instance) {
                tracing::warn!(%err, %instance, "could not show a controller to games again");
            }
        }
        // Give the controller threads a moment to unplug their mirrors.
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// Whether a controller should be hidden from games: when asked, and always while a virtual
/// pad stands in for it. Otherwise games see both and read the real pad through DirectInput,
/// where its trigger axes land on the right stick (the camera spins when L2 is touched).
pub fn wants_hidden(settings: &ControllerSettings, transport: Transport) -> bool {
    if settings.emulation == EmulationTarget::NativeUsb {
        return false;
    }
    settings.hide_from_games
        || match settings.emulation {
            EmulationTarget::Off => false,
            EmulationTarget::DualSense => transport == Transport::Bluetooth,
            _ => true,
        }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wired_dualsense_profile_does_not_hide_usb_after_switching_from_bluetooth() {
        let mut settings = ControllerSettings { emulation: EmulationTarget::DualSense, ..Default::default() };
        assert!(!wants_hidden(&settings, Transport::Usb));
        assert!(wants_hidden(&settings, Transport::Bluetooth));
        settings.emulation = EmulationTarget::Xbox360;
        assert!(wants_hidden(&settings, Transport::Usb));
        settings.hide_from_games = true;
        settings.emulation = EmulationTarget::NativeUsb;
        assert!(!wants_hidden(&settings, Transport::Usb));
    }
}
