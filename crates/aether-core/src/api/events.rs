/// Cross-plugin event system.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use serde_json::Value;
use tracing::debug;

type Handler = Box<dyn Fn(Value) + Send + Sync + 'static>;

/// Built-in event names.
pub mod events {
    pub const AETHER_READY: &str = "aether:ready";
    pub const LCU_CONNECTED: &str = "lcu:connected";
    pub const LCU_DISCONNECTED: &str = "lcu:disconnected";
    pub const PLUGIN_LOADED: &str = "aether:plugin-loaded";
    pub const PLUGIN_UNLOADED: &str = "aether:plugin-unloaded";
    pub const CLIENT_NAVIGATE: &str = "client:navigate";
}

#[derive(Default)]
pub struct EventBus {
    handlers: Mutex<HashMap<String, Vec<(u64, Handler)>>>,
    next_id: Mutex<u64>,
}

impl EventBus {
    pub fn on(&self, event: &str, handler: Handler) -> u64 {
        let mut id_lock = self.next_id.lock().unwrap();
        let id = *id_lock;
        *id_lock += 1;
        drop(id_lock);

        self.handlers
            .lock()
            .unwrap()
            .entry(event.to_string())
            .or_default()
            .push((id, handler));

        debug!("Registered handler {} for event '{}'", id, event);
        id
    }

    pub fn off(&self, id: u64) {
        let mut handlers = self.handlers.lock().unwrap();
        for listeners in handlers.values_mut() {
            listeners.retain(|(h_id, _)| *h_id != id);
        }
    }

    pub fn emit(&self, event: &str, data: Value) {
        debug!("Emitting event: '{}'", event);
        let handlers = self.handlers.lock().unwrap();
        if let Some(listeners) = handlers.get(event) {
            for (_, handler) in listeners {
                handler(data.clone());
            }
        }
    }
}
