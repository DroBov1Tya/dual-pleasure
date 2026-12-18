//! Stereo-linked transient emphasis for captured bass. No lookahead or audio storage.

pub struct Impact {
    peak: f32,
    bed: f32,
    mix: f32,
    decay: f32,
    follow: f32,
    slew: f32,
}

impl Impact {
    pub fn new(rate: u32) -> Self {
        let decay = |ms: f32| (-1000.0 / (ms * rate as f32)).exp();
        Self { peak: 0.0, bed: 0.0, mix: 0.0, decay: decay(32.0), follow: 1.0 - decay(145.0), slew: 1.0 - decay(5.0) }
    }

    /// Keep a shared gain for left/right so a hit stays on its original side.
    /// Track the background even in bypass so enabling focus doesn't replay the attack.
    pub fn process(&mut self, audio: &mut [f32], enabled: bool) -> [u8; 2] {
        let mut before = 0.0_f32;
        let mut after = 0.0_f32;
        let target = if enabled { 1.0 } else { 0.0 };
        for frame in audio.chunks_exact_mut(2) {
            let level = frame[0].abs().max(frame[1].abs());
            self.peak = level.max(self.peak * self.decay);
            self.bed += self.follow * (self.peak - self.bed);
            self.mix += self.slew * (target - self.mix);
            if (self.mix - target).abs() < 0.0001 {
                self.mix = target;
            }
            // Leave a little texture under sustained sounds. Never boost the source.
            // Ignore the normal peak-to-peak ripple of a sustained bass note.
            let contrast = (self.peak - self.bed) / (self.peak + 0.001);
            let onset = ((contrast - 0.18) / 0.42).clamp(0.0, 1.0);
            let gain = 1.0 - self.mix * 0.84 * (1.0 - onset);
            frame[0] *= gain;
            frame[1] *= gain;
            before = before.max(level);
            after = after.max(level * gain);
        }
        [before, after].map(|v| (v * 255.0).round() as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bypass_is_exact_and_switching_does_not_restart_the_envelope() {
        let mut fx = Impact::new(3000);
        let mut tone = vec![0.4; 6000];
        let original = tone.clone();
        assert_eq!(fx.process(&mut tone, false), [102, 102]);
        assert_eq!(tone, original);
        fx.process(&mut tone, true);
        assert!(tone[0] > 0.35 && tone[5999] < 0.08);
        let mut dry = original.clone();
        fx.process(&mut dry, false);
        assert_eq!(dry[5999], 0.4);
    }

    #[test]
    fn steady_bass_fades_and_a_new_hit_keeps_its_direction() {
        for rate in [3000, 44100, 48000] {
            let mut fx = Impact::new(rate);
            let mut bass: Vec<_> = (0..rate)
                .flat_map(|i| [0.2 * (std::f32::consts::TAU * 60.0 * i as f32 / rate as f32).sin(); 2])
                .collect();
            fx.process(&mut bass, true);
            assert!(bass[rate as usize..].iter().all(|v| v.abs() < 0.05));
            let mut hit = [0.9, -0.3];
            assert_eq!(fx.process(&mut hit, true), [230, 230]);
            assert_eq!(hit, [0.9, -0.3]);
            assert_eq!(fx.process(&mut [0.0; 128], true), [0, 0]);
        }
    }
}
