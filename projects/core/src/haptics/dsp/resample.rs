/// A streaming linear resampler for stereo. Plenty for haptics, which carry nothing above a
/// few hundred hertz.
pub struct Resampler {
    /// Input samples per output sample.
    step: f64,
    /// Position of the next output sample, in input samples after `prev`.
    phase: f64,
    prev: (f32, f32),
}

impl Resampler {
    pub fn new(input_rate: u32, output_rate: u32) -> Self {
        Self { step: input_rate as f64 / output_rate.max(1) as f64, phase: 0.0, prev: (0.0, 0.0) }
    }

    /// Takes one input frame; appends the output frames that fall before it.
    pub fn push(&mut self, left: f32, right: f32, out: &mut Vec<f32>) {
        while self.phase < 1.0 {
            let t = self.phase as f32;
            out.push(self.prev.0 + (left - self.prev.0) * t);
            out.push(self.prev.1 + (right - self.prev.1) * t);
            self.phase += self.step;
        }
        self.phase -= 1.0;
        self.prev = (left, right);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames_out(input_rate: u32, output_rate: u32, frames_in: usize) -> usize {
        let mut r = Resampler::new(input_rate, output_rate);
        let mut out = Vec::new();
        for _ in 0..frames_in {
            r.push(0.5, -0.5, &mut out);
        }
        out.len() / 2
    }

    #[test]
    fn keeps_the_rate_ratio() {
        assert_eq!(frames_out(48_000, 48_000, 4_800), 4_800);
        assert!(frames_out(44_100, 48_000, 44_100).abs_diff(48_000) <= 1);
        assert!(frames_out(96_000, 48_000, 96_000).abs_diff(48_000) <= 1);
    }

    #[test]
    fn interpolates_between_frames() {
        let mut r = Resampler::new(1, 2);
        let mut out = Vec::new();
        r.push(1.0, 1.0, &mut out);
        r.push(3.0, 3.0, &mut out);
        // prev 0 → 1 at t = 0, 0.5; then 1 → 3 at t = 0, 0.5.
        assert_eq!(out, vec![0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 2.0, 2.0]);
    }
}
