use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Plugin manifest — corresponds to manifest.json in each plugin folder.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    /// Unique identifier: "com.author.plugin-name"
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub author: Option<String>,
    /// Path to compiled JS entry (relative to plugin dir)
    pub entry: String,
    /// Plugin dependencies: plugin-id -> semver range
    #[serde(default)]
    pub dependencies: HashMap<String, String>,
    /// Requested permissions
    #[serde(default)]
    pub permissions: Vec<Permission>,
    /// Minimum AetherLoader version required
    pub min_loader_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum Permission {
    FsRead,
    FsWrite,
    LcuRead,
    LcuWrite,
    Devtools,
    RcpHook,
    Network,
    DomUnrestricted,
}

/// Runtime state of a loaded plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginState {
    Pending,
    Initialized,
    Loaded,
    Error(String),
    Unloaded,
}

/// An installed and potentially running plugin.
#[derive(Debug)]
pub struct PluginInstance {
    pub manifest: PluginManifest,
    pub state: PluginState,
    pub enabled: bool,
}

impl PluginInstance {
    pub fn new(manifest: PluginManifest) -> Self {
        Self {
            manifest,
            state: PluginState::Pending,
            enabled: true,
        }
    }
}
