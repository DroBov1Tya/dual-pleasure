use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Scales every channel by `percent` (0..=100).
    pub fn dimmed(self, percent: u8) -> Self {
        let p = percent.min(100) as u16;
        let f = |c: u8| ((c as u16 * p) / 100) as u8;
        Self::new(f(self.r), f(self.g), f(self.b))
    }

    /// A colour of the wheel, `hue` in degrees.
    pub fn from_hue(hue: f32) -> Self {
        let h = hue.rem_euclid(360.0) / 60.0;
        let x = 1.0 - (h % 2.0 - 1.0).abs();
        let (r, g, b) = match h as u32 {
            0 => (1.0, x, 0.0),
            1 => (x, 1.0, 0.0),
            2 => (0.0, 1.0, x),
            3 => (0.0, x, 1.0),
            4 => (x, 0.0, 1.0),
            _ => (1.0, 0.0, x),
        };
        let c = |v: f32| (v * 255.0).round() as u8;
        Self::new(c(r), c(g), c(b))
    }
}

/// How the light bar moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LightEffect {
    /// The chosen colour, steady.
    Static,
    /// The chosen colour, fading in and out.
    Breathing { period_ms: u32 },
    /// Every hue in turn.
    Rainbow { period_ms: u32 },
    /// Green when full through red when empty; blinks while low.
    Battery,
    /// Off.
    Off,
}

/// The five white player-indicator LEDs under the DualSense touchpad.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "mask", rename_all = "snake_case")]
pub enum PlayerLeds {
    /// The pattern of the XInput slot games see the pad in, as on a PS5.
    Player,
    /// Lit like a bar graph by the battery level.
    Battery,
    Off,
    /// Bits 0..=4, left to right.
    Custom(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayerLedBrightness {
    High,
    Medium,
    Low,
}

/// The orange LED of the DualSense mute button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MicLed {
    /// The mute button turns it on and off, as on a console.
    Toggle,
    Off,
    On,
    Pulse,
}

/// Everything about a controller's lights.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LightSettings {
    pub color: Color,
    /// 0..=100.
    pub brightness: u8,
    pub effect: LightEffect,
    /// When emulating a DualShock 4, the game may set the light bar colour itself.
    pub follow_game: bool,
    pub player_leds: PlayerLeds,
    pub player_led_brightness: PlayerLedBrightness,
    pub mic_led: MicLed,
}

impl Default for LightSettings {
    fn default() -> Self {
        Self {
            color: Color::new(0x40, 0x60, 0xff),
            brightness: 100,
            effect: LightEffect::Static,
            follow_game: true,
            player_leds: PlayerLeds::Player,
            player_led_brightness: PlayerLedBrightness::High,
            mic_led: MicLed::Toggle,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hue_wheel_primaries() {
        assert_eq!(Color::from_hue(0.0), Color::new(255, 0, 0));
        assert_eq!(Color::from_hue(120.0), Color::new(0, 255, 0));
        assert_eq!(Color::from_hue(240.0), Color::new(0, 0, 255));
        assert_eq!(Color::from_hue(360.0), Color::new(255, 0, 0));
    }
}
