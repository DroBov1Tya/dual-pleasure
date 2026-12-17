use dp_core::Engine;
use tauri::{AppHandle, Emitter};

/// Pushes the controller list to the window each time it changes.
pub fn forward_controllers(app: AppHandle, engine: Engine) {
    let mut rx = engine.controllers();
    tauri::async_runtime::spawn(async move {
        loop {
            let list = rx.borrow_and_update().clone();
            if let Err(err) = app.emit("controllers", list) {
                tracing::warn!(%err, "could not send the controller list to the window");
            }
            if rx.changed().await.is_err() {
                break;
            }
        }
    });
}
