use serde::{Deserialize, Serialize};

use super::{ControllerId, ControllerKind, Transport};
use crate::settings::EmulationTarget;

/// Everything a client shows about one connected controller.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ControllerInfo {
    pub id: ControllerId,
    pub kind: ControllerKind,
    pub transport: Transport,
    pub battery: Option<Battery>,
    pub emulation: EmulationState,
    /// The XInput slot (0..=3) games see this controller in, when known.
    pub player: Option<u32>,
    /// Whether the physical device is hidden from games through HidHide.
    pub hidden: bool,
    /// Why the pad could not be hidden when it should be: games then see it twice.
    #[serde(default)]
    pub hiding_problem: Option<String>,
    pub haptics: HapticsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Battery {
    /// 0..=100.
    pub percent: u8,
    pub charge: ChargeState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChargeState {
    Discharging,
    Charging,
    Full,
}

/// Whether the controller is mirrored as a virtual Xbox 360 pad.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "detail", rename_all = "snake_case")]
pub enum EmulationState {
    /// The controller is a real XInput pad and needs no mirror.
    Native,
    /// Turned off in the controller's settings: games talk to the pad directly.
    Off,
    /// Being set up (the virtual wired DualSense takes a moment to attach).
    Starting(EmulationTarget),
    Active(EmulationTarget),
    /// Wanted but impossible, with the reason (usually: usbip-win2 is not installed).
    Failed(String),
}

/// Whether game sound is turned into haptics on this controller.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "detail", rename_all = "snake_case")]
pub enum HapticsState {
    Off,
    /// Running, into the named audio output.
    Active(String),
    /// Wanted but not possible here, with the reason (Bluetooth, another model, no device).
    Unavailable(String),
    Failed(String),
}
