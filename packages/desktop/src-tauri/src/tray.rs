use tauri::{App, Manager};

pub fn setup_tray(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    // System tray is configured in tauri.conf.json
    // This function handles tray events
    Ok(())
}
