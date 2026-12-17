//! Off Windows there is no ViGEmBus; everything says so.

use std::sync::Arc;

use super::{BusError, Notification, TargetKind, XGamepad};

pub struct Bus;

impl Bus {
    pub fn connect() -> Result<Self, BusError> {
        Err(BusError::Unsupported)
    }
}

pub struct Target;

impl Target {
    pub fn plug(
        _bus: Arc<super::Bus>,
        _kind: TargetKind,
        _on: Box<dyn FnMut(Notification) + Send>,
    ) -> Result<Self, BusError> {
        Err(BusError::Unsupported)
    }

    pub fn submit_xbox(&mut self, _report: &XGamepad) -> Result<(), BusError> {
        Err(BusError::Unsupported)
    }

    pub fn submit_ds4(&mut self, _report: &[u8; 63]) -> Result<(), BusError> {
        Err(BusError::Unsupported)
    }

    pub fn user_index(&mut self) -> Option<u32> {
        None
    }
}
