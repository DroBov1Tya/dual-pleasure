//! Packets in the DualSenseX (DSX) mod format, so mods written for DSX drive our pads too.
//!
//! `{"instructions":[{"type":1,"parameters":[0,2,22,2,5,8]}]}`: property names in any case,
//! instruction types and trigger modes as DSX numbers them. Unknown instructions are
//! reported back as unsupported, never fatal.

use std::time::Duration;

use dp_protocol::feedback::{Color, MicLed, Rumble, TriggerEffect};
use serde_json::{Value, json};

use crate::session::RemotePatch;

/// What one DSX instruction asks, for which controller (`None` is the one DSX would pick:
/// the first).
pub enum Action {
    Status,
    Patch(Option<usize>, RemotePatch),
    Reset(Option<usize>),
    Unsupported(String),
}

/// Whether a JSON object is a DSX packet.
pub fn is_dsx(packet: &Value) -> bool {
    field(packet, "instructions").is_some_and(Value::is_array)
}

pub fn parse(packet: &Value) -> Vec<Action> {
    let Some(Value::Array(list)) = field(packet, "instructions") else { return vec![] };
    list.iter().map(instruction).collect()
}

fn instruction(item: &Value) -> Action {
    let kind = field(item, "type").and_then(instruction_type);
    let params: Vec<i64> = match field(item, "parameters") {
        Some(Value::Array(ps)) => ps.iter().map(|p| p.as_i64().or_else(|| p.as_f64().map(|f| f as i64)).unwrap_or(0)).collect(),
        _ => vec![],
    };
    let p = |i: usize| params.get(i).copied().unwrap_or(0);
    let ctrl = || (p(0) >= 0).then(|| p(0) as usize);
    let byte = |i: usize| p(i).clamp(0, 255) as u8;

    match kind {
        Some(0) => Action::Status,
        Some(1) => {
            let Some(effect) = trigger_mode(p(2), &params[params.len().min(3)..]) else {
                return Action::Unsupported(format!("trigger mode {}", p(2)));
            };
            let mut patch = RemotePatch::default();
            match p(1) {
                1 => patch.left_trigger = Some(effect),
                2 => patch.right_trigger = Some(effect),
                _ => {
                    patch.left_trigger = Some(effect.clone());
                    patch.right_trigger = Some(effect);
                }
            }
            Action::Patch(ctrl(), patch)
        }
        Some(2) => {
            let mut color = Color::new(byte(1), byte(2), byte(3));
            if params.len() > 4 {
                color = color.dimmed((byte(4) as u32 * 100 / 255) as u8);
            }
            Action::Patch(ctrl(), RemotePatch { light: Some(color), ..RemotePatch::default() })
        }
        Some(5) => {
            let led = match p(1) {
                0 => MicLed::On,
                1 => MicLed::Pulse,
                _ => MicLed::Off,
            };
            Action::Patch(ctrl(), RemotePatch { mic_led: Some(led), ..RemotePatch::default() })
        }
        Some(6) => {
            let mask = [0b00100, 0b01010, 0b10101, 0b11011, 0b11111, 0][p(1).clamp(0, 5) as usize];
            Action::Patch(ctrl(), RemotePatch { player_leds: Some(mask), ..RemotePatch::default() })
        }
        Some(7) => Action::Reset(ctrl()),
        Some(9) => {
            let rumble = Rumble { large: byte(1), small: byte(2) };
            let duration = Duration::from_millis(p(3).clamp(1, 5000) as u64);
            Action::Patch(ctrl(), RemotePatch { rumble: Some((rumble, duration)), ..RemotePatch::default() })
        }
        Some(other) => Action::Unsupported(format!("instruction type {other}")),
        None => Action::Unsupported("instruction without a type".into()),
    }
}

fn instruction_type(v: &Value) -> Option<i64> {
    if let Some(n) = v.as_i64() {
        return Some(n);
    }
    let names = ["getdsxstatus", "triggerupdate", "rgbupdate", "playerled", "triggerthreshold", "micled", "playerlednewrevision", "resettousersettings", "tomode", "rumble", "haptics", "audio"];
    let name = v.as_str()?.to_ascii_lowercase();
    names.iter().position(|n| *n == name).map(|i| i as i64)
}

/// DSX's trigger modes onto ours. `v` holds the values after the mode.
fn trigger_mode(mode: i64, v: &[i64]) -> Option<TriggerEffect> {
    let a = |i: usize| v.get(i).copied().unwrap_or(0).clamp(0, 255) as u8;
    let feedback = |start, strength| TriggerEffect::Feedback { start, strength };
    Some(match mode {
        0 | 20 => TriggerEffect::Off,
        1 => TriggerEffect::Weapon { start: 6, end: 8, strength: 8 }, // GameCube: a wall near the end
        2 => feedback(0, 2),
        3 => feedback(0, 3),
        4 => feedback(0, 6),
        5 => feedback(0, 7),
        6 | 7 => feedback(0, 8),
        8 => TriggerEffect::Vibration { position: 0, amplitude: 8, frequency: 40 },
        9 => TriggerEffect::Machine { start: 1, end: 9, amplitude_a: 7, amplitude_b: 0, frequency: 10, period: 2 },
        10 => feedback(0, 5),
        11 => TriggerEffect::Machine { start: 1, end: 9, amplitude_a: 7, amplitude_b: 2, frequency: 30, period: 5 },
        13 => feedback(a(0), a(1)),
        14 => TriggerEffect::Bow { start: a(0), end: a(1), strength: a(2), snap_force: a(3) },
        15 => TriggerEffect::Galloping { start: a(0), end: a(1), first_foot: a(2), second_foot: a(3), frequency: a(4) },
        16 => TriggerEffect::Weapon { start: a(0), end: a(1), strength: a(2) },
        17 => TriggerEffect::Vibration { position: a(0), amplitude: a(1), frequency: a(2) },
        18 => TriggerEffect::Machine { start: a(0), end: a(1), amplitude_a: a(2), amplitude_b: a(3), frequency: a(4), period: a(5) },
        19 => TriggerEffect::Vibration { position: 0, amplitude: 8, frequency: 10 },
        21 => feedback(a(0), a(1)),
        22 => TriggerEffect::Weapon { start: a(0), end: a(1), strength: a(2) },
        23 => TriggerEffect::Vibration { position: a(0), amplitude: a(1), frequency: a(2) },
        24 => TriggerEffect::Slope { start: a(0), end: a(1), start_strength: a(2), end_strength: a(3) },
        25 => TriggerEffect::MultiFeedback { strengths: std::array::from_fn(|i| a(i).min(8)) },
        26 => TriggerEffect::MultiVibration { frequency: a(0), amplitudes: std::array::from_fn(|i| a(i + 1).min(8)) },
        _ => return None,
    })
}

/// A property by name, in any case.
fn field<'a>(v: &'a Value, name: &str) -> Option<&'a Value> {
    v.as_object()?.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v)
}

/// The answer DSX gives: status and the connected devices.
pub fn reply(devices: Vec<Value>, diagnostics: Vec<String>) -> Value {
    let battery = devices.first().and_then(|d| d.get("BatteryLevel")).cloned().unwrap_or(json!(0));
    json!({
        "Status": "DSX Received UDP Instructions",
        "TimeReceived": format!("{:?}", std::time::SystemTime::now()),
        "isControllerConnected": !devices.is_empty(),
        "BatteryLevel": battery,
        "Devices": devices,
        "Diagnostics": diagnostics,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weapon_on_right_trigger() {
        let packet: Value = serde_json::from_str(r#"{"Instructions":[{"Type":1,"Parameters":[0,2,22,2,5,8]}]}"#).unwrap();
        assert!(is_dsx(&packet));
        let actions = parse(&packet);
        let Action::Patch(Some(0), patch) = &actions[0] else { panic!("not a patch") };
        assert_eq!(patch.right_trigger, Some(TriggerEffect::Weapon { start: 2, end: 5, strength: 8 }));
        assert_eq!(patch.left_trigger, None);
    }

    #[test]
    fn rgb_rumble_and_unknown() {
        let packet: Value = serde_json::from_str(
            r#"{"instructions":[
                {"type":"RGBUpdate","parameters":[-1,255,0,0]},
                {"type":9,"parameters":[0,200,100,300]},
                {"type":10,"parameters":[0]}]}"#,
        )
        .unwrap();
        let actions = parse(&packet);
        assert!(matches!(&actions[0], Action::Patch(None, p) if p.light == Some(Color::new(255, 0, 0))));
        assert!(matches!(&actions[1], Action::Patch(Some(0), p) if p.rumble.is_some()));
        assert!(matches!(&actions[2], Action::Unsupported(_)));
    }

    #[test]
    fn multi_vibration_reads_frequency_then_amplitudes() {
        let v = [30, 1, 2, 3, 4, 5, 6, 7, 8, 9, 9];
        let effect = trigger_mode(26, &v).unwrap();
        assert_eq!(effect, TriggerEffect::MultiVibration { frequency: 30, amplitudes: [1, 2, 3, 4, 5, 6, 7, 8, 8, 8] });
    }
}
