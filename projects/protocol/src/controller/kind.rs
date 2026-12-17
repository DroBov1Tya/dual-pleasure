use serde::{Deserialize, Serialize};

/// The model of a controller, which decides how it is spoken to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControllerKind {
    DualSense,
    DualSenseEdge,
    DualShock4,
    Xbox,
    /// Any other gamepad: read through its HID descriptor and laid out like a standard pad.
    Generic,
}

impl ControllerKind {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::DualSense => "DualSense",
            Self::DualSenseEdge => "DualSense Edge",
            Self::DualShock4 => "DualShock 4",
            Self::Xbox => "Xbox Controller",
            Self::Generic => "Gamepad",
        }
    }

    /// Whether the pad has adaptive triggers.
    pub fn has_adaptive_triggers(self) -> bool {
        matches!(self, Self::DualSense | Self::DualSenseEdge)
    }

    /// Whether the pad needs a virtual Xbox pad for games that only know XInput.
    pub fn needs_emulation(self) -> bool {
        !matches!(self, Self::Xbox)
    }
}

/// The link a controller is connected over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Transport {
    Usb,
    Bluetooth,
    /// Read through the system XInput API; the link underneath is not known.
    XInput,
}
