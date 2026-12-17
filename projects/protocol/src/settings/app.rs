use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    /// Closing the window keeps the app in the tray, so controllers keep working.
    pub close_to_tray: bool,
    pub start_minimized: bool,
    pub remote_api: RemoteApiSettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self { close_to_tray: true, start_minimized: false, remote_api: RemoteApiSettings::default() }
    }
}

/// The local UDP port game mods send trigger and light commands to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RemoteApiSettings {
    pub enabled: bool,
    pub port: u16,
}

impl Default for RemoteApiSettings {
    fn default() -> Self {
        Self { enabled: true, port: 6969 }
    }
}
