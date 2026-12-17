use serde::{Deserialize, Serialize};

use crate::feedback::FeedbackState;
use crate::input::InputState;

/// A live look at one controller, for the tester: what it reports and what it is sent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Telemetry {
    pub input: InputState,
    pub feedback: FeedbackState,
    /// Input reports received per second.
    pub report_rate: u32,
    /// Values queued for the virtual Xbox, sampled alongside this input frame.
    #[serde(default)]
    pub xbox: Option<XboxTrace>,
    /// Captured bass peaks before and after transient shaping, prior to master gain.
    #[serde(default)]
    pub bass_peaks: Option<[u8; 2]>,
}

/// Peaks cover every report from the start of the last LT pull until release.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct XboxTrace {
    pub lt: u8,
    pub rx: i16,
    pub ry: i16,
    pub samples: u32,
    pub peak_rx: u16,
    pub peak_ry: u16,
}
