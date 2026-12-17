//! The one bus connection the app shares, made on first need and retried after failure.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use dp_protocol::system::DriverState;

use super::{Bus, BusError};

const RETRY: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct BusSlot {
    state: Mutex<SlotState>,
}

#[derive(Default)]
struct SlotState {
    bus: Option<Arc<Bus>>,
    error: Option<(BusError, Instant)>,
}

impl BusSlot {
    pub fn get(&self) -> Result<Arc<Bus>, BusError> {
        let mut state = self.state.lock().expect("bus slot");
        if let Some(bus) = &state.bus {
            return Ok(bus.clone());
        }
        if let Some((err, at)) = &state.error
            && at.elapsed() < RETRY
        {
            return Err(err.clone());
        }
        match Bus::connect() {
            Ok(bus) => {
                tracing::info!("connected to ViGEmBus");
                state.error = None;
                state.bus = Some(bus.clone());
                Ok(bus)
            }
            Err(err) => {
                if err == BusError::Unsupported {
                    tracing::debug!(%err, "ViGEmBus unavailable");
                } else {
                    tracing::warn!(%err, "ViGEmBus unavailable");
                }
                state.error = Some((err.clone(), Instant::now()));
                Err(err)
            }
        }
    }

    pub fn status(&self) -> DriverState {
        match self.get() {
            Ok(_) => DriverState::Ready,
            Err(BusError::NotInstalled) => DriverState::Missing,
            Err(BusError::Unsupported) => DriverState::Unsupported,
            Err(err) => DriverState::Error(err.to_string()),
        }
    }
}
