use std::time::Duration;

use dp_core::Engine;
use dp_protocol::controller::{ControllerId, ControllerInfo, Telemetry};
use dp_protocol::feedback::Rumble;
use tauri::State;

use super::{CommandResult, text};

#[tauri::command]
pub fn list_controllers(engine: State<'_, Engine>) -> Vec<ControllerInfo> {
    engine.controllers().borrow().clone()
}

#[tauri::command]
pub fn telemetry(engine: State<'_, Engine>, id: ControllerId) -> Option<Telemetry> {
    engine.telemetry(&id)
}

/// Rumbles the large and small motors for `ms` milliseconds (at most five seconds).
#[tauri::command]
pub fn test_rumble(engine: State<'_, Engine>, id: ControllerId, large: u8, small: u8, ms: u64) -> CommandResult<()> {
    engine
        .test_rumble(&id, Rumble { large, small }, Duration::from_millis(ms.min(5000)))
        .map_err(text)
}

#[tauri::command]
pub fn trigger_zones(effect: dp_protocol::feedback::TriggerEffect) -> [u8; 10] {
    dp_core::trigger_zones(&effect)
}
