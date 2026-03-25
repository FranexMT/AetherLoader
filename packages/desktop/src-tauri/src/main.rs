#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod state;
mod tray;

use tauri::Manager;
use tracing_subscriber::fmt;

fn main() {
    fmt().with_env_filter("aether=debug,info").init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(state::AppState::default())
        .setup(|app| {
            tray::setup_tray(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::injection::inject_into_client,
            commands::injection::eject_from_client,
            commands::injection::get_injection_status,
            commands::injection::get_stats,
            commands::plugins::list_installed_plugins,
            commands::plugins::enable_plugin,
            commands::plugins::disable_plugin,
            commands::plugins::uninstall_plugin,
            commands::plugins::get_plugin_details,
            commands::marketplace::search_plugins,
            commands::marketplace::install_from_marketplace,
            commands::marketplace::check_updates,
            commands::settings::get_settings,
            commands::settings::update_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
