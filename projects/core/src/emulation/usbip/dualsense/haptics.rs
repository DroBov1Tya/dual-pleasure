//! The game's haptic audio: channels 3 and 4 of the four-channel 48 kHz stream, filtered
//! and brought down to the 3 kHz the pad takes over Bluetooth.

use ringbuf::traits::Producer;

use crate::emulation::usbip::HapticsTap;
use crate::haptics::dsp::Chain;

const RATE_IN: u32 = 48_000;
const RATE_OUT: u32 = 3_000;
/// Keeps clear of the 1.5 kHz limit of the 3 kHz stream.
const ANTI_ALIAS_HZ: f32 = 1_200.0;
const CHANNELS: usize = 4;
const LEFT: usize = 2;
const RIGHT: usize = 3;

pub struct Haptics {
    tap: HapticsTap,
    chain: Chain,
    stereo: Vec<f32>,
    out: Vec<f32>,
}

impl Haptics {
    pub fn new(tap: HapticsTap) -> Self {
        Self { tap, chain: Chain::new(RATE_IN, RATE_OUT, ANTI_ALIAS_HZ), stereo: Vec::new(), out: Vec::new() }
    }

    /// Takes one isochronous packet: interleaved 16-bit little-endian frames of four channels.
    pub fn feed(&mut self, packet: &[u8]) {
        self.stereo.clear();
        for frame in packet.as_chunks::<{ CHANNELS * 2 }>().0 {
            let sample = |ch: usize| i16::from_le_bytes([frame[ch * 2], frame[ch * 2 + 1]]) as f32 / 32768.0;
            self.stereo.push(sample(LEFT));
            self.stereo.push(sample(RIGHT));
        }
        self.out.clear();
        self.chain.process(&self.stereo, 2, &mut self.out);
        if let Some(producer) = self.tap.lock().expect("haptics tap").as_mut() {
            producer.push_slice(&self.out);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use ringbuf::HeapRb;
    use ringbuf::traits::{Consumer, Observer, Split};

    use super::*;

    #[test]
    fn a_second_of_48k_becomes_a_second_of_3k_from_the_haptic_channels() {
        let (producer, mut consumer) = HeapRb::<f32>::new(20_000).split();
        let mut h = Haptics::new(Arc::new(Mutex::new(Some(producer))));
        // 1000 packets of 48 frames; speaker channels loud, haptic channels a steady push.
        let mut packet = Vec::new();
        for _ in 0..48 {
            for ch in 0..4 {
                let v: i16 = if ch < 2 { 30_000 } else { 8_000 };
                packet.extend_from_slice(&v.to_le_bytes());
            }
        }
        for _ in 0..1000 {
            h.feed(&packet);
        }
        let n = consumer.occupied_len();
        assert!(n.abs_diff(6_000) <= 4, "3 kHz stereo for a second: {n}");
        let mut tail = vec![0f32; 2];
        consumer.skip(n - 2);
        consumer.pop_slice(&mut tail);
        assert!((tail[0] - 8_000.0 / 32768.0).abs() < 0.01, "haptic level passes, speaker does not: {}", tail[0]);
    }
}
