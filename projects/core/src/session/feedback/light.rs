use std::f32::consts::TAU;

use dp_protocol::controller::{Battery, ChargeState};
use dp_protocol::feedback::{Color, LightEffect, LightSettings};

/// Animations move at 30 frames a second, so the pad is not flooded with reports.
const FRAME_MS: u64 = 33;

/// The light bar colour of `settings` at time `now_ms`.
pub fn color(settings: &LightSettings, battery: Option<Battery>, now_ms: u64) -> Color {
    let t = now_ms - now_ms % FRAME_MS;
    let raw = match settings.effect {
        LightEffect::Off => return Color::default(),
        LightEffect::Static => settings.color,
        LightEffect::Breathing { period_ms } => {
            let phase = (t % period_ms.max(200) as u64) as f32 / period_ms.max(200) as f32;
            let level = 0.05 + 0.95 * (1.0 - (phase * TAU).cos()) / 2.0;
            settings.color.dimmed((level * 100.0) as u8)
        }
        LightEffect::Rainbow { period_ms } => {
            let phase = (t % period_ms.max(200) as u64) as f32 / period_ms.max(200) as f32;
            Color::from_hue(phase * 360.0)
        }
        LightEffect::Battery => battery_color(battery, t),
    };
    raw.dimmed(settings.brightness)
}

/// Red when empty through green when full; blinks below 15% unless charging.
fn battery_color(battery: Option<Battery>, t: u64) -> Color {
    let Some(b) = battery else { return Color::new(255, 255, 255) };
    let color = Color::from_hue(b.percent.min(100) as f32 * 1.2);
    let blinking = b.percent < 15 && b.charge == ChargeState::Discharging;
    if blinking && (t / 500) % 2 == 1 { Color::default() } else { color }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_respects_brightness() {
        let s = LightSettings { color: Color::new(200, 100, 0), brightness: 50, ..LightSettings::default() };
        assert_eq!(color(&s, None, 12345), Color::new(100, 50, 0));
    }

    #[test]
    fn breathing_goes_dark_and_bright() {
        let s = LightSettings {
            color: Color::new(200, 200, 200),
            effect: LightEffect::Breathing { period_ms: 2000 },
            ..LightSettings::default()
        };
        assert!(color(&s, None, 0).r < 20);
        assert!(color(&s, None, 990).r > 190);
    }

    #[test]
    fn low_battery_blinks() {
        let s = LightSettings { effect: LightEffect::Battery, ..LightSettings::default() };
        let low = Some(Battery { percent: 5, charge: ChargeState::Discharging });
        assert_ne!(color(&s, low, 0), Color::default());
        assert_eq!(color(&s, low, 528), Color::default());
        let full = Some(Battery { percent: 100, charge: ChargeState::Full });
        assert_eq!(color(&s, full, 0), Color::new(0, 255, 0));
    }
}
