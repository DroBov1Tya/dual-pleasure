use dp_protocol::feedback::{Rumble, TriggerEffect};
use dp_protocol::settings::TriggerSettings;

use super::RemoteState;

/// Below this a motor is too weak to bother the triggers with.
const RUMBLE_FLOOR: u8 = 12;

/// The effects for the left and right triggers.
///
/// A mod's effect wins over the profile's. While the game rumbles and rumble-to-triggers is
/// on, a trigger buzzes with its motor: left with the large one, right with the small one.
pub fn effects(settings: &TriggerSettings, remote: &RemoteState, rumble: Rumble) -> (TriggerEffect, TriggerEffect) {
    let pick = |remote: &Option<TriggerEffect>, own: &TriggerEffect| {
        remote.clone().filter(|_| settings.allow_remote).unwrap_or_else(|| own.clone())
    };
    let mut left = pick(&remote.left_trigger, &settings.left);
    let mut right = pick(&remote.right_trigger, &settings.right);
    if settings.rumble_to_triggers {
        if let Some(effect) = buzz(rumble.large, settings.rumble_to_triggers_strength, 30) {
            left = effect;
        }
        if let Some(effect) = buzz(rumble.small, settings.rumble_to_triggers_strength, 60) {
            right = effect;
        }
    }
    (left, right)
}

fn buzz(motor: u8, strength: u8, frequency: u8) -> Option<TriggerEffect> {
    if motor < RUMBLE_FLOOR || strength == 0 {
        return None;
    }
    let scaled = motor as u32 * strength.min(100) as u32 / 100;
    let amplitude = (1 + scaled * 7 / 255) as u8;
    Some(TriggerEffect::Vibration { position: 0, amplitude, frequency })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rumble_overrides_profile_only_while_strong_enough() {
        let settings = TriggerSettings {
            right: TriggerEffect::Feedback { start: 3, strength: 4 },
            rumble_to_triggers: true,
            rumble_to_triggers_strength: 100,
            ..TriggerSettings::default()
        };
        let remote = RemoteState::default();
        let (left, right) = effects(&settings, &remote, Rumble { large: 255, small: 5 });
        assert_eq!(left, TriggerEffect::Vibration { position: 0, amplitude: 8, frequency: 30 });
        assert_eq!(right, settings.right);
    }

    #[test]
    fn remote_wins_when_allowed() {
        let settings = TriggerSettings::default();
        let remote = RemoteState { left_trigger: Some(TriggerEffect::Weapon { start: 2, end: 5, strength: 8 }), ..RemoteState::default() };
        assert_eq!(effects(&settings, &remote, Rumble::OFF).0, remote.left_trigger.clone().unwrap());
    }
}
