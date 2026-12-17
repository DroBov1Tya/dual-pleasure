use std::time::Duration;

use dp_protocol::feedback::{Color, MicLed, Rumble, TriggerEffect};

/// What the engine may ask of a running session besides new settings.
#[derive(Clone, Debug)]
pub enum SessionCommand {
    /// Rumble for a while, over whatever the game asks.
    TestRumble { rumble: Rumble, duration: Duration },
    /// A game mod's request over the remote API.
    Remote(RemotePatch),
    /// Forget every remote request.
    RemoteReset,
    Stop,
}

/// Fields a mod set; `None` leaves the earlier value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemotePatch {
    pub left_trigger: Option<TriggerEffect>,
    pub right_trigger: Option<TriggerEffect>,
    pub light: Option<Color>,
    pub player_leds: Option<u8>,
    pub mic_led: Option<MicLed>,
    pub rumble: Option<(Rumble, Duration)>,
}
