//! What the person chose: per-controller profiles and the app's own preferences.

mod app;
mod controller;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::controller::ControllerId;

pub use app::{AppSettings, RemoteApiSettings};
pub use controller::{
    ControllerSettings, EmulationTarget, HapticsSettings, RumbleSettings, StickSettings, TouchpadClick,
    TriggerSettings,
};

/// The whole settings file.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub app: AppSettings,
    pub controllers: BTreeMap<ControllerId, ControllerSettings>,
}
