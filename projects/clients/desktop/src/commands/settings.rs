use dp_core::Engine;
use dp_protocol::controller::ControllerId;
use dp_protocol::settings::{AppSettings, ControllerSettings};
use tauri::State;

use super::{CommandResult, text};

#[tauri::command]
pub fn controller_settings(engine: State<'_, Engine>, id: ControllerId) -> ControllerSettings {
    engine.controller_settings(&id)
}

#[tauri::command]
pub async fn set_controller_settings(
    engine: State<'_, Engine>,
    id: ControllerId,
    settings: ControllerSettings,
) -> CommandResult<()> {
    engine.set_controller_settings(id, settings).await.map_err(text)
}

#[tauri::command]
pub fn app_settings(engine: State<'_, Engine>) -> AppSettings {
    engine.settings().app
}

#[tauri::command]
pub async fn set_app_settings(engine: State<'_, Engine>, settings: AppSettings) -> CommandResult<()> {
    engine.set_app_settings(settings).await.map_err(text)
}
