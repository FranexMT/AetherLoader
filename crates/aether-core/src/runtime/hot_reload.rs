/// Hot-reload support for plugin development.
///
/// Watches the plugin directory for changes, triggers recompilation
/// via the CLI, and signals the runtime to reload the plugin bundle.
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use anyhow::Result;
use tracing::{info, debug};

use crate::ipc::{IpcMessage, IpcTransport};

pub struct HotReloadWatcher {
    plugins_dir: PathBuf,
    transport: Arc<Box<dyn IpcTransport>>,
}

impl HotReloadWatcher {
    pub fn new(plugins_dir: PathBuf, transport: Arc<Box<dyn IpcTransport>>) -> Self {
        Self { plugins_dir, transport }
    }

    /// Start watching. Receives hot_reload messages from the CLI
    /// and triggers plugin reloads.
    pub fn handle_hot_reload(&self, plugin_id: &str, bundle_path: &str) -> Result<()> {
        info!("Hot-reloading plugin: {}", plugin_id);
        debug!("New bundle path: {}", bundle_path);

        // Signal the JS runtime to unload and reload the plugin
        // This is done by sending a message via the preload's event system
        let msg = IpcMessage::HotReload {
            plugin_id: plugin_id.to_string(),
            bundle_path: bundle_path.to_string(),
        };

        self.transport.send(&msg)?;
        Ok(())
    }
}
