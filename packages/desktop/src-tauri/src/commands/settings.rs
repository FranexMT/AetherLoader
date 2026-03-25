use tauri::State;
use crate::state::{AppState, AppSettings};

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> AppSettings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
pub fn update_settings(settings: AppSettings, state: State<'_, AppState>) -> Result<(), String> {
    *state.settings.lock().unwrap() = settings;
    // TODO: persist to disk (TOML or JSON config file)
    Ok(())
}
