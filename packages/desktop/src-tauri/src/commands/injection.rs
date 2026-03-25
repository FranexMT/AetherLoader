use tauri::State;
use serde::{Deserialize, Serialize};
use aether_inject::create_injector;
use crate::state::{AppState, InjectionStatus};
use tracing::{info, error};

#[derive(Serialize)]
pub struct Stats {
    plugins_loaded: usize,
    plugins_enabled: usize,
    client_connected: bool,
    loader_version: String,
}

#[tauri::command]
pub async fn inject_into_client(state: State<'_, AppState>) -> Result<(), String> {
    *state.injection_status.lock().unwrap() = InjectionStatus::Injecting;

    let injector = create_injector();
    let dll_path = get_dll_path();

    tokio::task::spawn_blocking(move || {
        let pid = injector.find_target_process()
            .map_err(|e| e.to_string())?;
        injector.inject(pid, &dll_path)
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| {
        *state.injection_status.lock().unwrap() = InjectionStatus::Error;
        e
    })?;

    *state.injection_status.lock().unwrap() = InjectionStatus::Connected;
    info!("Injection successful");
    Ok(())
}

#[tauri::command]
pub async fn eject_from_client(state: State<'_, AppState>) -> Result<(), String> {
    *state.injection_status.lock().unwrap() = InjectionStatus::Disconnected;
    Ok(())
}

#[tauri::command]
pub fn get_injection_status(state: State<'_, AppState>) -> InjectionStatus {
    state.injection_status.lock().unwrap().clone()
}

#[tauri::command]
pub fn get_stats(state: State<'_, AppState>) -> Stats {
    let connected = *state.injection_status.lock().unwrap() == InjectionStatus::Connected;
    Stats {
        plugins_loaded: 0, // TODO: query from IPC
        plugins_enabled: 0,
        client_connected: connected,
        loader_version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

fn get_dll_path() -> std::path::PathBuf {
    // In release builds, the DLL is next to the executable
    let exe = std::env::current_exe().unwrap_or_default();
    exe.parent().unwrap_or(std::path::Path::new("."))
        .join("aether_dll.dll")
}
