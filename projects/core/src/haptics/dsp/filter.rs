/// A 4th-order Butterworth low-pass: two cascaded biquads (RBJ cookbook), the shape
/// DualSenseY uses to keep only what the actuators can render.
pub struct LowPass {
    stages: [Biquad; 2],
}

/// Q of each stage of a 4th-order Butterworth.
const QS: [f32; 2] = [0.541_196_1, 1.306_563];

impl LowPass {
    pub fn new(sample_rate: f32, cutoff_hz: f32) -> Self {
        let cutoff = cutoff_hz.clamp(10.0, sample_rate * 0.45);
        Self { stages: QS.map(|q| Biquad::low_pass(sample_rate, cutoff, q)) }
    }

    pub fn process(&mut self, x: f32) -> f32 {
        let y = self.stages[0].process(x);
        self.stages[1].process(y)
    }
}

struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn low_pass(sample_rate: f32, cutoff: f32, q: f32) -> Self {
        let w0 = std::f32::consts::TAU * cutoff / sample_rate;
        let (sin, cos) = w0.sin_cos();
        let alpha = sin / (2.0 * q);
        let a0 = 1.0 + alpha;
        let b1 = (1.0 - cos) / a0;
        Self { b0: b1 / 2.0, b1, b2: b1 / 2.0, a1: -2.0 * cos / a0, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0 }
    }

    /// Transposed direct form II.
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The steady-state amplitude of a sine through the filter.
    fn gain_at(freq: f32) -> f32 {
        let rate = 48_000.0;
        let mut f = LowPass::new(rate, 160.0);
        let mut peak: f32 = 0.0;
        for n in 0..48_000 {
            let y = f.process((std::f32::consts::TAU * freq * n as f32 / rate).sin());
            if n > 24_000 {
                peak = peak.max(y.abs());
            }
        }
        peak
    }

    #[test]
    fn passes_bass_and_stops_treble() {
        assert!((gain_at(40.0) - 1.0).abs() < 0.05, "bass passes: {}", gain_at(40.0));
        assert!((gain_at(160.0) - 0.707).abs() < 0.05, "-3 dB at cutoff: {}", gain_at(160.0));
        assert!(gain_at(1_600.0) < 0.001, "treble stops: {}", gain_at(1_600.0));
    }
}
