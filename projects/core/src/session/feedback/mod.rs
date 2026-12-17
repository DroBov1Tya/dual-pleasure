//! What a controller should be told right now, from everything that has a say: its settings,
//! the game, a test, a mod, the battery and the clock.

mod leds;
mod light;
mod triggers;

use dp_protocol::controller::Battery;
use dp_protocol::feedback::{Color, FeedbackState, MicLed, Rumble, TriggerEffect};
use dp_protocol::settings::ControllerSettings;

use crate::device::Command;
use crate::emulation::GameFeedback;

/// What mods asked for, accumulated.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemoteState {
    pub left_trigger: Option<TriggerEffect>,
    pub right_trigger: Option<TriggerEffect>,
    pub light: Option<Color>,
    pub player_leds: Option<u8>,
    pub mic_led: Option<MicLed>,
}

pub struct Inputs<'a> {
    pub settings: &'a ControllerSettings,
    pub game: GameFeedback,
    /// A test or a mod's rumble, laid over the game's.
    pub extra_rumble: Rumble,
    pub remote: &'a RemoteState,
    pub battery: Option<Battery>,
    pub player: Option<u32>,
    /// The mic LED's state under [`MicLed::Toggle`].
    pub mic_on: bool,
    pub now_ms: u64,
    /// Sound is driving the actuators, at this level (0..=255).
    pub audio_haptics: Option<u8>,
}

pub fn compose(i: &Inputs) -> (Command, FeedbackState) {
    let s = i.settings;
    let rumble = i.game.rumble.scaled(s.rumble.intensity).max(i.extra_rumble);
    let allow_remote = s.triggers.allow_remote;

    let light = i
        .remote
        .light
        .filter(|_| allow_remote)
        .or(i.game.light.filter(|_| s.light.follow_game))
        .map(|c| c.dimmed(s.light.brightness))
        .unwrap_or_else(|| light::color(&s.light, i.battery, i.now_ms));

    let player_leds = i
        .remote
        .player_leds
        .filter(|_| allow_remote)
        .unwrap_or_else(|| leds::player_mask(s.light.player_leds, i.player, i.battery));

    let mic_led = match i.remote.mic_led.filter(|_| allow_remote).unwrap_or(s.light.mic_led) {
        MicLed::Toggle if i.mic_on => MicLed::On,
        MicLed::Toggle => MicLed::Off,
        other => other,
    };

    let (left_trigger, right_trigger) = triggers::effects(&s.triggers, i.remote, rumble);

    let command = Command {
        rumble,
        improved_rumble: s.rumble.improved_emulation,
        light,
        player_leds,
        player_led_brightness: s.light.player_led_brightness,
        mic_led,
        left_trigger: left_trigger.clone(),
        right_trigger: right_trigger.clone(),
        audio_haptics: i.audio_haptics.is_some(),
    };
    let state = FeedbackState {
        rumble,
        game_rumble: i.game.rumble,
        light,
        player_leds,
        mic_led: mic_led != MicLed::Off,
        left_trigger,
        right_trigger,
        haptics_level: i.audio_haptics.unwrap_or(0),
    };
    (command, state)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs<'a>(settings: &'a ControllerSettings, remote: &'a RemoteState) -> Inputs<'a> {
        Inputs {
            settings,
            game: GameFeedback::default(),
            extra_rumble: Rumble::OFF,
            remote,
            battery: None,
            player: Some(1),
            mic_on: false,
            now_ms: 0,
            audio_haptics: None,
        }
    }

    #[test]
    fn game_rumble_is_scaled_and_tests_add_over_it() {
        let mut settings = ControllerSettings::default();
        settings.rumble.intensity = 50;
        let remote = RemoteState::default();
        let mut i = inputs(&settings, &remote);
        i.game.rumble = Rumble { large: 200, small: 100 };
        i.extra_rumble = Rumble { large: 0, small: 255 };
        let (cmd, state) = compose(&i);
        assert_eq!(cmd.rumble, Rumble { large: 100, small: 255 });
        assert_eq!(state.game_rumble, Rumble { large: 200, small: 100 });
    }

    #[test]
    fn remote_light_wins_unless_refused() {
        let mut settings = ControllerSettings::default();
        let remote = RemoteState { light: Some(Color::new(255, 0, 0)), ..RemoteState::default() };
        assert_eq!(compose(&inputs(&settings, &remote)).0.light, Color::new(255, 0, 0));
        settings.triggers.allow_remote = false;
        assert_eq!(compose(&inputs(&settings, &remote)).0.light, settings.light.color);
    }

    #[test]
    fn mic_toggle_follows_state() {
        let settings = ControllerSettings::default();
        let remote = RemoteState::default();
        let mut i = inputs(&settings, &remote);
        assert_eq!(compose(&i).0.mic_led, MicLed::Off);
        i.mic_on = true;
        assert_eq!(compose(&i).0.mic_led, MicLed::On);
    }
}
