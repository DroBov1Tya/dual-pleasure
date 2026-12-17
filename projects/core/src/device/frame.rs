//! The two things that cross a driver: a frame read from the pad, and a command written to it.

use dp_protocol::controller::Battery;
use dp_protocol::feedback::{Color, MicLed, PlayerLedBrightness, Rumble, TriggerEffect};
use dp_protocol::input::InputState;

/// One parsed input report.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    pub input: InputState,
    pub battery: Option<Battery>,
}

/// Everything a pad is told in one output report. Fields a model lacks are ignored.
#[derive(Clone, Debug, PartialEq)]
pub struct Command {
    pub rumble: Rumble,
    /// DualSense: use the firmware's improved rumble emulation.
    pub improved_rumble: bool,
    pub light: Color,
    pub player_leds: u8,
    pub player_led_brightness: PlayerLedBrightness,
    pub mic_led: MicLed,
    pub left_trigger: TriggerEffect,
    pub right_trigger: TriggerEffect,
    /// DualSense: sound drives the actuators, so rumble must not claim them while idle.
    pub audio_haptics: bool,
}

impl Default for Command {
    fn default() -> Self {
        Self {
            rumble: Rumble::OFF,
            improved_rumble: true,
            light: Color::default(),
            player_leds: 0,
            player_led_brightness: PlayerLedBrightness::High,
            mic_led: MicLed::Off,
            left_trigger: TriggerEffect::Off,
            right_trigger: TriggerEffect::Off,
            audio_haptics: false,
        }
    }
}
