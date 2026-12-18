//! Adaptive trigger effects as the DualSense takes them: a mode byte and ten parameters.
//!
//! The encodings follow the community reverse engineering of the trigger modes (Nielk1's
//! trigger effect generator). Out-of-range parameters are clamped, never refused.

use dp_protocol::feedback::TriggerEffect;

const MODE_OFF: u8 = 0x05;
const MODE_FEEDBACK: u8 = 0x21;
const MODE_BOW: u8 = 0x22;
const MODE_GALLOPING: u8 = 0x23;
const MODE_WEAPON: u8 = 0x25;
const MODE_VIBRATION: u8 = 0x26;
const MODE_MACHINE: u8 = 0x27;

const OFF: [u8; 11] = [MODE_OFF, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

pub fn encode(effect: &TriggerEffect) -> [u8; 11] {
    match *effect {
        TriggerEffect::Off => OFF,
        TriggerEffect::Feedback { start, strength } => {
            let start = start.min(9) as usize;
            let mut zones = [0u8; 10];
            zones[start..].fill(strength.min(8));
            zoned(MODE_FEEDBACK, &zones, None)
        }
        TriggerEffect::Weapon { start, end, strength } => {
            let start = start.clamp(2, 7);
            let end = end.clamp(start + 1, 8);
            let mut out = pair(MODE_WEAPON, start, end);
            out[3] = strength.clamp(1, 8) - 1;
            out
        }
        TriggerEffect::Vibration { position, amplitude, frequency } => {
            let position = position.min(9) as usize;
            let mut zones = [0u8; 10];
            zones[position..].fill(amplitude.min(8));
            zoned(MODE_VIBRATION, &zones, Some(frequency.max(1)))
        }
        TriggerEffect::Bow { start, end, strength, snap_force } => {
            let start = start.min(7);
            let end = end.clamp(start + 1, 8);
            let force = ((strength.clamp(1, 8) - 1) & 7) as u16
                | (((snap_force.clamp(1, 8) - 1) & 7) as u16) << 3;
            let mut out = pair(MODE_BOW, start, end);
            out[3..5].copy_from_slice(&force.to_le_bytes());
            out
        }
        TriggerEffect::Galloping { start, end, first_foot, second_foot, frequency } => {
            let start = start.min(8);
            let end = end.clamp(start + 1, 9);
            let first = first_foot.min(6);
            let second = second_foot.clamp(first + 1, 7);
            let mut out = pair(MODE_GALLOPING, start, end);
            out[3] = (second & 7) | ((first & 7) << 3);
            out[4] = frequency.max(1);
            out
        }
        TriggerEffect::Machine { start, end, amplitude_a, amplitude_b, frequency, period } => {
            let start = start.clamp(1, 8);
            let end = end.clamp(start + 1, 9);
            let mut out = pair(MODE_MACHINE, start, end);
            out[3] = (amplitude_a.min(7) & 7) | ((amplitude_b.min(7) & 7) << 3);
            out[4] = frequency.max(1);
            out[5] = period;
            out
        }
        TriggerEffect::Slope { start, end, start_strength, end_strength } => {
            let start = start.min(8) as usize;
            let end = (end as usize).clamp(start + 1, 9);
            let (a, b) = (start_strength.clamp(1, 8) as f32, end_strength.clamp(1, 8) as f32);
            let mut zones = [0u8; 10];
            for (i, zone) in zones.iter_mut().enumerate().skip(start) {
                let t = ((i - start) as f32 / (end - start) as f32).min(1.0);
                *zone = (a + (b - a) * t).round() as u8;
            }
            zoned(MODE_FEEDBACK, &zones, None)
        }
        TriggerEffect::MultiFeedback { strengths } => zoned(MODE_FEEDBACK, &strengths, None),
        TriggerEffect::MultiVibration { frequency, amplitudes } => {
            zoned(MODE_VIBRATION, &amplitudes, Some(frequency.max(1)))
        }
        TriggerEffect::Raw { bytes } => bytes,
    }
}

/// An effect given as a force for each of the ten zones; zones with 0 are left free.
fn zoned(mode: u8, forces: &[u8; 10], frequency: Option<u8>) -> [u8; 11] {
    let mut active: u16 = 0;
    let mut packed: u32 = 0;
    for (i, &force) in forces.iter().enumerate() {
        if force > 0 {
            active |= 1 << i;
            packed |= (((force.min(8) - 1) & 7) as u32) << (3 * i);
        }
    }
    if active == 0 {
        return OFF;
    }
    let mut out = [0u8; 11];
    out[0] = mode;
    out[1..3].copy_from_slice(&active.to_le_bytes());
    out[3..7].copy_from_slice(&packed.to_le_bytes());
    if let Some(f) = frequency {
        out[9] = f;
    }
    out
}

/// An effect bounded by two zones.
fn pair(mode: u8, start: u8, end: u8) -> [u8; 11] {
    let zones: u16 = (1 << start) | (1 << end);
    let mut out = [0u8; 11];
    out[0] = mode;
    out[1..3].copy_from_slice(&zones.to_le_bytes());
    out
}

/// Preview the actual clamped output, including the ten packed resistance zones.
/// For paired modes show the active span and peak force. Galloping has fixed taps.
pub fn trigger_zones(effect: &TriggerEffect) -> [u8; 10] {
    if matches!(effect, TriggerEffect::Raw { .. }) {
        return [0; 10];
    }
    let report = encode(effect);
    let mask = u16::from_le_bytes([report[1], report[2]]);
    let mut zones = [0; 10];
    match report[0] {
        MODE_FEEDBACK | MODE_VIBRATION => {
            let packed = u32::from_le_bytes([report[3], report[4], report[5], report[6]]);
            for (i, zone) in zones.iter_mut().enumerate() {
                if mask & (1 << i) != 0 {
                    *zone = 1 + ((packed >> (3 * i)) & 7) as u8;
                }
            }
        }
        MODE_MACHINE | MODE_WEAPON | MODE_BOW | MODE_GALLOPING => {
            let a = report[3] & 7;
            let strength = match report[0] {
                MODE_MACHINE => a.max((report[3] >> 3) & 7) + 1,
                MODE_GALLOPING => 4,
                _ => a + 1,
            };
            let first = mask.trailing_zeros() as usize;
            let last = mask.ilog2() as usize;
            zones[first..=last].fill(strength);
        }
        _ => {}
    }
    zones
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feedback_from_middle() {
        let out = encode(&TriggerEffect::Feedback { start: 5, strength: 8 });
        assert_eq!(out[0], MODE_FEEDBACK);
        assert_eq!(u16::from_le_bytes([out[1], out[2]]), 0b11_1110_0000);
        let packed = u32::from_le_bytes([out[3], out[4], out[5], out[6]]);
        assert_eq!(packed, 0o77777 << 15);
    }

    #[test]
    fn weapon() {
        let out = encode(&TriggerEffect::Weapon { start: 2, end: 5, strength: 8 });
        assert_eq!(out, [MODE_WEAPON, 0b0010_0100, 0, 7, 0, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn vibration_carries_frequency() {
        let out = encode(&TriggerEffect::Vibration { position: 0, amplitude: 1, frequency: 40 });
        assert_eq!(out[0], MODE_VIBRATION);
        assert_eq!(u16::from_le_bytes([out[1], out[2]]), 0x3FF);
        assert_eq!(&out[3..7], &[0, 0, 0, 0], "amplitude 1 packs as zero");
        assert_eq!(out[9], 40);
    }

    #[test]
    fn zero_force_everywhere_is_off() {
        assert_eq!(encode(&TriggerEffect::MultiFeedback { strengths: [0; 10] }), OFF);
        assert_eq!(encode(&TriggerEffect::Feedback { start: 3, strength: 0 }), OFF);
    }

    #[test]
    fn slope_rises_to_end_then_holds() {
        let out = encode(&TriggerEffect::Slope { start: 0, end: 9, start_strength: 1, end_strength: 8 });
        let packed = u32::from_le_bytes([out[3], out[4], out[5], out[6]]);
        assert_eq!(packed & 7, 0);
        assert_eq!((packed >> 27) & 7, 7);
    }

    #[test]
    fn zone_preview_matches_clamped_output() {
        let bow = TriggerEffect::Bow { start: 9, end: 0, strength: 6, snap_force: 8 };
        assert_eq!(trigger_zones(&bow), [0, 0, 0, 0, 0, 0, 0, 6, 6, 0]);
        let strengths = [0, 8, 3, 5, 0, 1, 2, 0, 4, 6];
        assert_eq!(trigger_zones(&TriggerEffect::MultiFeedback { strengths }), strengths);
        assert_eq!(trigger_zones(&TriggerEffect::Off), [0; 10]);
    }

    #[test]
    fn parameters_are_clamped() {
        let out = encode(&TriggerEffect::Weapon { start: 0, end: 0, strength: 99 });
        assert_eq!(out, encode(&TriggerEffect::Weapon { start: 2, end: 3, strength: 8 }));
    }
}
