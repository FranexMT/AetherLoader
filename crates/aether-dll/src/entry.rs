//! Post-injection initialization.
use tracing::info;

pub fn initialize() {
    // Small delay to ensure the process has fully loaded
    std::thread::sleep(std::time::Duration::from_millis(500));

    info!("AetherLoader DLL entry: starting initialization");
    aether_core::initialize();
}

pub fn shutdown() {
    aether_core::shutdown();
}
