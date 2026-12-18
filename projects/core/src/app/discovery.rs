//! Finding controllers as they connect.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use hidapi::HidApi;

use super::Shared;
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
            if let Err(err) = tokio::task::spawn_blocking(move || scan(&s, &a, &d)).await {
                tracing::warn!(%err, "controller scan failed");
            }
        }
    });
}

fn scan(shared: &Shared, api: &Mutex<Option<HidApi>>, duplicates: &Mutex<HashSet<String>>) {
    let mut api = api.lock().expect("hidapi");
    match api.as_mut() {
        Some(api) => {
            if let Err(err) = api.refresh_devices() {
                tracing::warn!(%err, "could not list HID devices");
                return;
            }
        }
        None => match HidApi::new() {
            Ok(fresh) => *api = Some(fresh),
            Err(err) => {
                tracing::error!(%err, "HID is unavailable");
                return;
            }
        },
    }
    let api = api.as_ref().expect("hidapi is set");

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
        let mut routing = shared.routing.lock().expect("routing");
        if routing.stopped {
            return;
        }
        let sessions = shared.sessions.lock().expect("sessions");
        // The same pad over both USB and Bluetooth, or our own virtual wired pad (it answers
        // with the real pad's address): keep the first.
        if sessions.iter().any(|s| s.id == opened.id && !s.is_finished()) {
            duplicates.insert(candidate.path.clone());
            continue;
        }
        drop(sessions);
        let settings = shared.settings.controller(&opened.id);
        shared.apply_hiding(&mut routing, &opened.id, &opened.path, &settings, opened.transport);
        let handle = session::spawn(opened, settings, shared.runtime.clone());
        shared.sessions.lock().expect("sessions").push(handle);
    }
}
