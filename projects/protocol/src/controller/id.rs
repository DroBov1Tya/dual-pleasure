use std::fmt;

use serde::{Deserialize, Serialize};

/// A stable name for one physical controller.
///
/// For PlayStation pads it is the Bluetooth MAC, so a pad keeps its profile whether it is
/// plugged in or paired. Xbox pads seen through XInput are named by their slot.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ControllerId(pub String);

impl ControllerId {
    pub fn from_mac(mac: [u8; 6]) -> Self {
        let parts: Vec<String> = mac.iter().map(|b| format!("{b:02x}")).collect();
        Self(parts.join(":"))
    }

    pub fn xinput_slot(slot: u32) -> Self {
        Self(format!("xinput-{slot}"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ControllerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_is_lowercase_colon_separated() {
        let id = ControllerId::from_mac([0xA0, 0x5A, 0x5E, 0x01, 0x02, 0xFF]);
        assert_eq!(id.as_str(), "a0:5a:5e:01:02:ff");
    }
}
