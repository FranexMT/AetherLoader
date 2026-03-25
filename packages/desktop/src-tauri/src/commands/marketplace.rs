use tauri::State;
use serde::{Deserialize, Serialize};
use crate::state::AppState;

const MARKETPLACE_API: &str = "https://marketplace.aetherloader.dev/api";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketplacePlugin {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub version: String,
    pub downloads: u64,
    pub verified: bool,
    pub category: String,
}

#[tauri::command]
pub async fn search_plugins(
    query: Option<String>,
    category: Option<String>,
) -> Result<Vec<MarketplacePlugin>, String> {
    // TODO: implement actual HTTP request to marketplace API
    // For now return empty vec — the frontend has mock data
    Ok(vec![])
}

#[tauri::command]
pub async fn install_from_marketplace(
    id: String,
    version: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let plugins_dir = std::path::PathBuf::from(&state.settings.lock().unwrap().plugins_dir);

    // TODO: implement:
    // 1. GET /api/plugins/:id/download/:version -> redirect to R2 URL
    // 2. Download the bundle zip
    // 3. Extract to plugins_dir/<id>/
    // 4. Verify SHA-256 hash

    tracing::info!("Installing plugin {}@{} to {:?}", id, version, plugins_dir);
    Ok(())
}

#[tauri::command]
pub async fn check_updates(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    // TODO: compare installed plugin versions with marketplace latest
    Ok(vec![])
}
