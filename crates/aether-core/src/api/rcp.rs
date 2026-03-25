/// Riot Client Platform (RCP) hook system.
///
/// The LoL client uses RCP to register UI plugins. We intercept these
/// registrations to allow AetherLoader plugins to modify or hook into
/// Riot's own UI components.
use std::collections::HashMap;
use std::sync::Mutex;
use tracing::debug;

/// Registry of RCP hooks registered by AetherLoader plugins.
#[derive(Default)]
pub struct RcpRegistry {
    /// plugin_id -> list of RCP names to hook
    pre_hooks: Mutex<HashMap<String, Vec<String>>>,
    post_hooks: Mutex<HashMap<String, Vec<String>>>,
}

impl RcpRegistry {
    /// Register a pre-init hook: fires BEFORE the target RCP plugin loads.
    pub fn pre_init(&self, rcp_name: &str, plugin_id: &str) {
        debug!("Plugin '{}' registered pre-init hook for '{}'", plugin_id, rcp_name);
        self.pre_hooks
            .lock()
            .unwrap()
            .entry(rcp_name.to_string())
            .or_default()
            .push(plugin_id.to_string());
    }

    /// Register a post-init hook: fires AFTER the target RCP plugin loads.
    pub fn post_init(&self, rcp_name: &str, plugin_id: &str) {
        debug!("Plugin '{}' registered post-init hook for '{}'", plugin_id, rcp_name);
        self.post_hooks
            .lock()
            .unwrap()
            .entry(rcp_name.to_string())
            .or_default()
            .push(plugin_id.to_string());
    }

    pub fn get_pre_hooks(&self, rcp_name: &str) -> Vec<String> {
        self.pre_hooks
            .lock()
            .unwrap()
            .get(rcp_name)
            .cloned()
            .unwrap_or_default()
    }

    pub fn get_post_hooks(&self, rcp_name: &str) -> Vec<String> {
        self.post_hooks
            .lock()
            .unwrap()
            .get(rcp_name)
            .cloned()
            .unwrap_or_default()
    }
}
