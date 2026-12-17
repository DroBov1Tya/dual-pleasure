use thiserror::Error;

#[derive(Clone, Debug, Error, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum BusError {
    #[error("ViGEmBus is not installed")]
    NotInstalled,
    #[error("ViGEmBus refused this client's version")]
    VersionMismatch,
    #[error("ViGEmBus could not be opened (Windows error {0})")]
    AccessFailed(u32),
    #[error("ViGEmBus has no free slot for another pad")]
    NoFreeSlot,
    #[error("ViGEmBus call failed (Windows error {0})")]
    Call(u32),
    #[error("virtual pads need Windows")]
    Unsupported,
}
