//! The state of what the app relies on outside itself: drivers and the remote API.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemStatus {
    /// ViGEmBus makes the virtual pads.
    pub vigem: DriverState,
    /// HidHide hides physical pads from games.
    pub hidhide: DriverState,
    /// usbip-win2 attaches the virtual wired DualSense.
    pub usbip: DriverState,
    /// The UDP port the remote API listens on, when it does.
    pub remote_api_port: Option<u16>,
    pub settings_path: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "detail", rename_all = "snake_case")]
pub enum DriverState {
    Ready,
    Missing,
    Unsupported,
    Error(String),
}
