//! From the common input shape to what each virtual pad takes. Pure, so it is tested on any
//! platform.

mod ds4;
mod stick;
pub(crate) mod xbox;

pub use ds4::ds4_report;
pub use stick::deadzone;
pub use xbox::xbox_gamepad;
