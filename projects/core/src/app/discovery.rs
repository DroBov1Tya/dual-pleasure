//! Finding controllers as they connect.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use dp_protocol::controller::ControllerId;
use hidapi::HidApi;

use super::Shared;
use crate::device::{Opened, candidates};
use crate::session;

const SCAN_EVERY: Duration = Duration::from_secs(1);

pub fn spawn(shared: Arc<Shared>) {
    let api: Arc<Mutex<Option<HidApi>>> = Arc::new(Mutex::new(None));
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(SCAN_EVERY);
        loop {
            tick.tick().await;
            let (s, a) = (shared.clone(), api.clone());
            match tokio::task::spawn_blocking(move || scan(&s, &a)).await {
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
fn scan(shared: &Shared, api: &Mutex<Option<HidApi>>) -> Vec<(ControllerId, String, bool)> {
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
    for candidate in candidates(api) {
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
        let mut sessions = shared.sessions.lock().expect("sessions");
        // The same pad over both USB and Bluetooth: keep the first link.
        if sessions.iter().any(|s| s.id == opened.id && !s.is_finished()) {
            continue;
        }
        let settings = shared.settings.controller(&opened.id);
        let hide = settings.hide_from_games;
        let handle = session::spawn(opened, settings, shared.bus.clone());
        started.push((handle.id.clone(), handle.path.clone(), hide));
        sessions.push(handle);
    }
    started
}
