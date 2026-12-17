use dp_core::Engine;
use tauri::{AppHandle, Manager, Runtime, Window, WindowEvent};

pub fn show<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Closing the window hides it to the tray when the settings say so: controllers keep
/// working while a game runs.
pub fn on_event(window: &Window, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event {
        let to_tray = window.app_handle().state::<Engine>().settings().app.close_to_tray;
        if to_tray {
            api.prevent_close();
            let _ = window.hide();
        }
    }
}
