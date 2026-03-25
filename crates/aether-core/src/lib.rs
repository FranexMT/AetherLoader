pub mod platform;
pub mod cef;
pub mod runtime;
pub mod api;
pub mod ipc;

use anyhow::Result;
use tracing::info;

/// Initialize AetherLoader after DLL injection.
/// Called from DllMain in a separate thread to avoid loader lock.
pub fn initialize() {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter("aether=debug")
        .init();

    info!("AetherLoader initializing...");

    if let Err(e) = init_internal() {
        tracing::error!("AetherLoader initialization failed: {}", e);
    }
}

fn init_internal() -> Result<()> {
    let platform = platform::create_platform();

    // Install CEF hooks
    platform.install_hooks()?;

    // Start IPC server for communication with desktop app
    let _ipc = platform.create_ipc_server()?;

    info!("AetherLoader initialized successfully");
    Ok(())
}

/// Shutdown AetherLoader. Called on DLL_PROCESS_DETACH.
pub fn shutdown() {
    info!("AetherLoader shutting down");
}
