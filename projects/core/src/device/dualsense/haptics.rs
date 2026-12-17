//! Haptics over Bluetooth. Without the USB audio device, the pad takes its actuators' sound
//! in output report 0x32: 32 stereo frames of signed 8-bit PCM at 3 kHz per report, one
//! report every 10.67 ms. Layout as found by SAxense (egormanga/SAxense) and used by
//! DualSenseY.

use crate::device::link;

pub const REPORT_LEN: usize = 141;
/// Stereo samples per report: 32 frames.
pub const SAMPLES: usize = 64;
pub const SAMPLE_RATE: u32 = 3_000;
/// The time one report plays for: 32 frames at 3 kHz.
pub const PERIOD_NANOS: u64 = 1_000_000_000 * (SAMPLES as u64 / 2) / SAMPLE_RATE as u64;

const REPORT_ID: u8 = 0x32;
/// Sub-packet 0x11 with its "sized" bit, length 7, and a payload whose meaning is not
/// documented; the last byte before the next header counts reports.
const CONTROL: [u8; 8] = [0x91, 0x07, 0xFE, 0x00, 0x00, 0x00, 0x00, 0xFF];
/// Sub-packet 0x12 with its "sized" bit: the PCM, 64 bytes.
const PCM_HEADER: [u8; 2] = [0x92, SAMPLES as u8];

/// Builds one haptics report from interleaved left/right samples.
pub fn report(counter: u8, pcm: &[i8; SAMPLES]) -> [u8; REPORT_LEN] {
    let mut r = [0u8; REPORT_LEN];
    r[0] = REPORT_ID;
    r[2..10].copy_from_slice(&CONTROL);
    r[10] = counter;
    r[11..13].copy_from_slice(&PCM_HEADER);
    for (byte, sample) in r[13..13 + SAMPLES].iter_mut().zip(pcm) {
        *byte = *sample as u8;
    }
    link::seal_bluetooth_output(&mut r);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_matches_the_known_packet() {
        let mut pcm = [0i8; SAMPLES];
        pcm[0] = -1;
        pcm[1] = 127;
        let r = report(5, &pcm);
        assert_eq!(&r[..13], &[0x32, 0x00, 0x91, 0x07, 0xFE, 0, 0, 0, 0, 0xFF, 5, 0x92, 0x40]);
        assert_eq!((r[13], r[14]), (0xFF, 0x7F));
        assert!(r[77..137].iter().all(|&b| b == 0));
        let crc = u32::from_le_bytes(r[137..141].try_into().unwrap());
        assert_eq!(crc, link::bluetooth_crc(0xA2, &r[..137]));
    }

    #[test]
    fn period_is_ten_and_two_thirds_ms() {
        assert_eq!(PERIOD_NANOS, 10_666_666);
    }
}
