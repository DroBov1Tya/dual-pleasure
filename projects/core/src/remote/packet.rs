use std::time::Duration;

use dp_protocol::controller::ControllerId;
use dp_protocol::feedback::{Color, MicLed, Rumble, TriggerEffect};
use serde::{Deserialize, Serialize};

use crate::session::RemotePatch;

/// One request from a mod.
///
/// ```json
/// {"controller": 0,
///  "right_trigger": {"mode": "weapon", "start": 2, "end": 5, "strength": 8},
///  "light": {"r": 255, "g": 0, "b": 0},
///  "rumble": {"large": 200, "small": 0, "duration_ms": 300}}
/// ```
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Packet {
    /// Which controller: its id, its index in connection order, or every one when absent.
    pub controller: Option<Target>,
    pub left_trigger: Option<TriggerEffect>,
    pub right_trigger: Option<TriggerEffect>,
    pub light: Option<Color>,
    pub player_leds: Option<u8>,
    pub mic_led: Option<MicLed>,
    pub rumble: Option<TimedRumble>,
    /// Forget everything earlier packets set, before applying this one.
    pub reset: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Target {
    Index(usize),
    Id(ControllerId),
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct TimedRumble {
    pub large: u8,
    pub small: u8,
    pub duration_ms: u64,
}

impl Packet {
    pub fn patch(&self) -> RemotePatch {
        RemotePatch {
            left_trigger: self.left_trigger.clone(),
            right_trigger: self.right_trigger.clone(),
            light: self.light,
            player_leds: self.player_leds,
            mic_led: self.mic_led,
            rumble: self.rumble.map(|r| {
                (Rumble { large: r.large, small: r.small }, Duration::from_millis(r.duration_ms.min(10_000)))
            }),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Reply {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub controllers: Vec<ControllerId>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_documented_example() {
        let p: Packet = serde_json::from_str(
            r#"{"controller": 0,
                "right_trigger": {"mode": "weapon", "start": 2, "end": 5, "strength": 8},
                "light": {"r": 255, "g": 0, "b": 0},
                "rumble": {"large": 200, "small": 0, "duration_ms": 300}}"#,
        )
        .unwrap();
        assert_eq!(p.controller, Some(Target::Index(0)));
        let patch = p.patch();
        assert_eq!(patch.right_trigger, Some(TriggerEffect::Weapon { start: 2, end: 5, strength: 8 }));
        assert_eq!(patch.rumble.unwrap().1, Duration::from_millis(300));
    }

    #[test]
    fn id_target_and_unknown_fields() {
        let p: Packet = serde_json::from_str(r#"{"controller": "aa:bb:cc:dd:ee:ff", "reset": true}"#).unwrap();
        assert_eq!(p.controller, Some(Target::Id(ControllerId("aa:bb:cc:dd:ee:ff".into()))));
        assert!(serde_json::from_str::<Packet>(r#"{"bogus": 1}"#).is_err());
    }
}
