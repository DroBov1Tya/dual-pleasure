use serde::{Deserialize, Serialize};

use crate::feedback::{LightSettings, TriggerEffect};

/// One controller's profile.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ControllerSettings {
    pub emulation: EmulationTarget,
    /// Hide the physical pad from games with HidHide, so they see only the virtual one.
    pub hide_from_games: bool,
    pub rumble: RumbleSettings,
    pub triggers: TriggerSettings,
    pub sticks: StickSettings,
    pub light: LightSettings,
    pub touchpad_click: TouchpadClick,
    pub haptics: HapticsSettings,
}

impl Default for ControllerSettings {
    fn default() -> Self {
        Self {
            // Virtual pads exist only on Windows (USB/IP); elsewhere games read the pad.
            emulation: if cfg!(windows) { EmulationTarget::Xbox360 } else { EmulationTarget::Off },
            hide_from_games: false,
            rumble: RumbleSettings::default(),
            triggers: TriggerSettings::default(),
            sticks: StickSettings::default(),
            light: LightSettings::default(),
            touchpad_click: TouchpadClick::Back,
            haptics: HapticsSettings::default(),
        }
    }
}

/// The virtual pad a controller is mirrored as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EmulationTarget {
    /// No mirror: games that support the pad natively talk to it directly.
    Off,
    /// Physical USB DualSense. Leave audio and all output reports to the game.
    NativeUsb,
    /// The widest support: every XInput game.
    Xbox360,
    /// For games and Steam Input that know PlayStation pads: gyro and touchpad pass through,
    /// and the game may set the light bar.
    DualShock4,
    /// A DualSense on Bluetooth shown to games as one on a cable (USB/IP, usbip-win2), so
    /// games made for it drive its haptics and adaptive triggers wirelessly.
    DualSense,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RumbleSettings {
    /// Percent of what the game asks, 0..=200.
    pub intensity: u16,
    /// DualSense only: the newer firmware rumble emulation, closer to classic motors.
    pub improved_emulation: bool,
}

impl Default for RumbleSettings {
    fn default() -> Self {
        Self { intensity: 100, improved_emulation: true }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TriggerSettings {
    pub left: TriggerEffect,
    pub right: TriggerEffect,
    /// While the game rumbles, the triggers buzz with it: left with the large motor, right
    /// with the small one.
    pub rumble_to_triggers: bool,
    /// Percent, 0..=100.
    pub rumble_to_triggers_strength: u8,
    /// Commands from game mods over the remote API take precedence over `left`/`right`.
    pub allow_remote: bool,
}

impl Default for TriggerSettings {
    fn default() -> Self {
        Self {
            left: TriggerEffect::Off,
            right: TriggerEffect::Off,
            rumble_to_triggers: false,
            rumble_to_triggers_strength: 60,
            allow_remote: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StickSettings {
    /// Radial dead zone, percent of the stick's travel, 0..=50.
    pub left_deadzone: u8,
    pub right_deadzone: u8,
}

impl Default for StickSettings {
    fn default() -> Self {
        Self { left_deadzone: 5, right_deadzone: 5 }
    }
}

/// What a touchpad click becomes on a virtual Xbox pad.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TouchpadClick {
    Back,
    Guide,
    None,
}

/// Haptics from sound: what Windows plays, kept to its low end, sent to the DualSense's
/// actuators through its USB audio device (channels 3 and 4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HapticsSettings {
    pub enabled: bool,
    /// Percent, 0..=400.
    pub gain: u16,
    /// Sound above this is left out, 40..=400 Hz.
    pub cutoff_hz: u16,
    /// Suppress sustained bass in loopback audio while retaining impacts.
    pub impact_focus: bool,
    /// The pad's audio output by name; `None` picks the first DualSense.
    pub device: Option<String>,
}

impl Default for HapticsSettings {
    fn default() -> Self {
        Self { enabled: false, gain: 100, cutoff_hz: 160, impact_focus: false, device: None }
    }
}
