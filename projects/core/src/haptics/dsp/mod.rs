//! Turning game sound into haptics: keep the low end, at the rate the pad plays.

mod filter;
mod impact;
pub use impact::Impact;
mod resample;

pub use filter::LowPass;
pub use resample::Resampler;

/// Stereo sound in, stereo haptics out: filtered, then resampled.
pub struct Chain {
    filters: [LowPass; 2],
    resampler: Resampler,
}

impl Chain {
    pub fn new(input_rate: u32, output_rate: u32, cutoff_hz: f32) -> Self {
        Self {
            filters: [LowPass::new(input_rate as f32, cutoff_hz), LowPass::new(input_rate as f32, cutoff_hz)],
            resampler: Resampler::new(input_rate, output_rate),
        }
    }

    /// Takes interleaved frames of `channels` samples (mono is used for both sides; beyond
    /// two, the rest are ignored) and appends interleaved stereo haptics to `out`.
    pub fn process(&mut self, input: &[f32], channels: usize, out: &mut Vec<f32>) {
        if channels == 0 {
            return;
        }
        for frame in input.chunks_exact(channels) {
            let left = frame[0];
            let right = if channels > 1 { frame[1] } else { frame[0] };
            let l = self.filters[0].process(left);
            let r = self.filters[1].process(right);
            self.resampler.push(l, r, out);
        }
    }
}
