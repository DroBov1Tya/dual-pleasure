//! Dual Pleasure for the desktop: a Tauri window over the engine. The window draws and asks;
//! the engine decides.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod shell;

use anyhow::Result;
use dp_core::Engine;
use tauri::Manager;
use tracing_subscriber::EnvFilter;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,dp_core=debug")))
        .init();

    // Use the sidebar artwork for the window and tray at every display scale.
    let mut context = tauri::generate_context!();
    context.set_default_window_icon(Some(tauri::include_image!("icons/128x128.png")));

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| shell::window::show(app)))
        .setup(|app| {
            let config = app.path().config_dir()?;
            let engine = tauri::async_runtime::block_on(async { Engine::start(config) })?;
            app.manage(engine.clone());
            shell::bridge::forward_controllers(app.handle().clone(), engine.clone());
            shell::tray::install(app)?;
            let start_minimized = engine.settings().app.start_minimized;
            if !start_minimized {
                shell::window::show(app.handle());
            }
            Ok(())
        })
        .on_window_event(shell::window::on_event)
        .invoke_handler(tauri::generate_handler![
            commands::controllers::list_controllers,
            commands::controllers::telemetry,
            commands::controllers::trigger_zones,
            commands::controllers::test_rumble,
            commands::settings::controller_settings,
            commands::settings::set_controller_settings,
            commands::settings::app_settings,
            commands::settings::set_app_settings,
            commands::system::system_status,
            commands::system::audio_outputs,
        ])
        .build(context)?
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                app.state::<Engine>().shutdown();
            }
        });
    Ok(())
}
