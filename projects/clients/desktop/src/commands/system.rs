use dp_core::Engine;
use dp_protocol::system::SystemStatus;
use tauri::State;

/// Every audio output by name, for choosing where haptics from sound go.
#[tauri::command]
pub async fn audio_outputs(engine: State<'_, Engine>) -> Result<Vec<String>, String> {
    let engine = engine.inner().clone();
    tauri::async_runtime::spawn_blocking(move || engine.audio_outputs())
        .await
        .map_err(|e| e.to_string())
}

/// Asks the bus, so it may take a moment when ViGEmBus is missing: run off the main thread.
#[tauri::command]
pub async fn system_status(engine: State<'_, Engine>) -> Result<SystemStatus, String> {
    let engine = engine.inner().clone();
    tauri::async_runtime::spawn_blocking(move || engine.system_status())
        .await
        .map_err(|e| e.to_string())
}
