//! The physical controllers: which USB and Bluetooth devices are ours, and how to read
//! their reports and write their feedback, model by model.

mod catalog;
mod driver;
pub mod dualsense;
mod dualshock4;
mod generic;
mod frame;
mod link;
pub mod xinput;

pub use catalog::{Candidate, candidates};
pub use driver::Opened;
pub use frame::{Command, Frame};
pub use link::instance_id_from_path;

#[cfg(test)]
pub fn parse_ds4_for_tests(report: &[u8]) -> Option<Frame> {
    dualshock4::parse(report)
}
