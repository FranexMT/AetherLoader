use tauri::State;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plugin {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub author: Option<String>,
    pub enabled: bool,
    pub has_update: bool,
}

#[tauri::command]
pub fn list_installed_plugins(state: State<'_, AppState>) -> Vec<Plugin> {
    let plugins_dir = PathBuf::from(&state.settings.lock().unwrap().plugins_dir);

    if !plugins_dir.exists() {
        return vec![];
    }

    std::fs::read_dir(&plugins_dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|entry| {
            let manifest_path = entry.path().join("manifest.json");
            let content = std::fs::read_to_string(&manifest_path).ok()?;
            let manifest: serde_json::Value = serde_json::from_str(&content).ok()?;

            // Check if plugin is disabled (disabled.lock file exists)
            let enabled = !entry.path().join("disabled.lock").exists();

            Some(Plugin {
                id: manifest["id"].as_str()?.to_string(),
                name: manifest["name"].as_str()?.to_string(),
                version: manifest["version"].as_str()?.to_string(),
                description: manifest["description"].as_str().map(String::from),
                author: manifest["author"].as_str().map(String::from),
                enabled,
                has_update: false, // TODO: check marketplace
            })
        })
        .collect()
}

#[tauri::command]
pub fn enable_plugin(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let plugins_dir = PathBuf::from(&state.settings.lock().unwrap().plugins_dir);
    let lock_file = plugins_dir.join(&id).join("disabled.lock");
    if lock_file.exists() {
        std::fs::remove_file(&lock_file).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn disable_plugin(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let plugins_dir = PathBuf::from(&state.settings.lock().unwrap().plugins_dir);
    let lock_file = plugins_dir.join(&id).join("disabled.lock");
    std::fs::write(&lock_file, "").map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn uninstall_plugin(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let plugins_dir = PathBuf::from(&state.settings.lock().unwrap().plugins_dir);
    let plugin_dir = plugins_dir.join(&id);
    if plugin_dir.exists() {
        std::fs::remove_dir_all(&plugin_dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn get_plugin_details(id: String, state: State<'_, AppState>) -> Result<Plugin, String> {
    list_installed_plugins(state)
        .into_iter()
        .find(|p| p.id == id)
        .ok_or_else(|| format!("Plugin '{}' not found", id))
}
