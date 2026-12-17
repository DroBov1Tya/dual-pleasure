//! Finding controllers as they connect.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use dp_protocol::controller::ControllerId;
use hidapi::HidApi;

use super::Shared;
use super::shared::wants_hidden;
use crate::device::{Opened, candidates};
use crate::session;

const SCAN_EVERY: Duration = Duration::from_secs(1);

pub fn spawn(shared: Arc<Shared>) {
    let api: Arc<Mutex<Option<HidApi>>> = Arc::new(Mutex::new(None));
    // Devices that turned out to be a pad already open under another path: our own virtual
    // wired DualSense, or the same pad on its other link. Skipped while they stay listed.
    let duplicates: Arc<Mutex<HashSet<String>>> = Arc::new(Mutex::new(HashSet::new()));
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(SCAN_EVERY);
        loop {
            tick.tick().await;
            let (s, a, d) = (shared.clone(), api.clone(), duplicates.clone());
            match tokio::task::spawn_blocking(move || scan(&s, &a, &d)).await {
                Ok(started) => {
                    for (id, path, hide) in started {
                        if hide {
                            shared.apply_hiding(id, path, true).await;
                        }
                    }
                }
                Err(err) => tracing::warn!(%err, "controller scan failed"),
            }
        }
    });
}

/// Opens every controller that is not open yet and starts its session. Returns what was
/// started, with whether its settings want it hidden from games.
fn scan(
    shared: &Shared,
    api: &Mutex<Option<HidApi>>,
    duplicates: &Mutex<HashSet<String>>,
) -> Vec<(ControllerId, String, bool)> {
    let mut api = api.lock().expect("hidapi");
    match api.as_mut() {
        Some(api) => {
            if let Err(err) = api.refresh_devices() {
                tracing::warn!(%err, "could not list HID devices");
                return vec![];
            }
        }
        None => match HidApi::new() {
            Ok(fresh) => *api = Some(fresh),
            Err(err) => {
                tracing::error!(%err, "HID is unavailable");
                return vec![];
            }
        },
    }
    let api = api.as_ref().expect("hidapi is set");

    let mut started = Vec::new();
    let found = candidates(api);
    let mut duplicates = duplicates.lock().expect("duplicates");
    duplicates.retain(|path| found.iter().any(|c| &c.path == path));
    for candidate in found {
        if duplicates.contains(&candidate.path) {
            continue;
        }
        let known = {
            let sessions = shared.sessions.lock().expect("sessions");
            sessions.iter().any(|s| s.path == candidate.path && !s.is_finished())
        };
        if known {
            continue;
        }
        let opened = match Opened::open(api, &candidate) {
            Ok(o) => o,
            Err(err) => {
                tracing::debug!(%err, path = %candidate.path, "could not open a controller");
                continue;
            }
        };
        // Our own virtual DualShock 4: never mirror it again.
        if crate::emulation::usbip::is_own_virtual(&opened.id) {
            duplicates.insert(candidate.path.clone());
            continue;
        }
        let mut sessions = shared.sessions.lock().expect("sessions");
        // The same pad over both USB and Bluetooth, or our own virtual wired pad (it answers
        // with the real pad's address): keep the first.
        if sessions.iter().any(|s| s.id == opened.id && !s.is_finished()) {
            duplicates.insert(candidate.path.clone());
            continue;
        }
        let settings = shared.settings.controller(&opened.id);
        let hide = wants_hidden(&settings);
        let handle = session::spawn(opened, settings, shared.runtime.clone());
        started.push((handle.id.clone(), handle.path.clone(), hide));
        sessions.push(handle);
    }
    started
}
