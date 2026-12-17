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
}
