use std::collections::HashMap;
use std::path::{Path, PathBuf};
use anyhow::{Result, bail};
use tracing::{info, warn, debug};

use super::lifecycle::{PluginManifest, PluginInstance, PluginState};

/// Scans a plugins directory and returns all valid plugin manifests.
pub fn discover_plugins(plugins_dir: &Path) -> Vec<PluginManifest> {
    let mut plugins = Vec::new();

    let entries = match std::fs::read_dir(plugins_dir) {
        Ok(e) => e,
        Err(e) => {
            warn!("Failed to read plugins dir: {}", e);
            return plugins;
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();

        // Pattern 1: top-level .js files
        if path.is_file() && path.extension().map_or(false, |e| e == "js") {
            if let Some(manifest) = manifest_from_js_file(&path) {
                plugins.push(manifest);
            }
            continue;
        }

        // Pattern 2: subdirectory with manifest.json + index.js
        if path.is_dir() {
            let manifest_path = path.join("manifest.json");
            if manifest_path.exists() {
                if let Some(manifest) = load_manifest(&manifest_path) {
                    plugins.push(manifest);
                }
            }
        }
    }

    info!("Discovered {} plugins in {:?}", plugins.len(), plugins_dir);
    plugins
}

fn manifest_from_js_file(path: &Path) -> Option<PluginManifest> {
    let stem = path.file_stem()?.to_string_lossy().to_string();
    Some(PluginManifest {
        id: format!("local.{}", stem),
        name: stem.clone(),
        version: "0.0.0".into(),
        description: None,
        author: None,
        entry: path.to_string_lossy().to_string(),
        dependencies: HashMap::new(),
        permissions: vec![],
        min_loader_version: None,
    })
}

fn load_manifest(manifest_path: &Path) -> Option<PluginManifest> {
    let content = std::fs::read_to_string(manifest_path).ok()?;
    match serde_json::from_str(&content) {
        Ok(m) => Some(m),
        Err(e) => {
            warn!("Invalid manifest at {:?}: {}", manifest_path, e);
            None
        }
    }
}

/// Resolve plugin load order using topological sort of dependency graph.
pub fn resolve_load_order(manifests: &[PluginManifest]) -> Result<Vec<PluginManifest>> {
    let by_id: HashMap<&str, &PluginManifest> = manifests
        .iter()
        .map(|m| (m.id.as_str(), m))
        .collect();

    let mut visited = HashMap::new();
    let mut order = Vec::new();

    for manifest in manifests {
        visit(manifest, &by_id, &mut visited, &mut order)?;
    }

    Ok(order)
}

fn visit<'a>(
    manifest: &'a PluginManifest,
    by_id: &HashMap<&str, &'a PluginManifest>,
    visited: &mut HashMap<String, bool>,
    order: &mut Vec<PluginManifest>,
) -> Result<()> {
    match visited.get(&manifest.id) {
        Some(true) => return Ok(()),                    // already processed
        Some(false) => bail!("Circular dependency detected: {}", manifest.id),
        None => {}
    }

    visited.insert(manifest.id.clone(), false); // mark as in-progress

    for dep_id in manifest.dependencies.keys() {
        if let Some(dep) = by_id.get(dep_id.as_str()) {
            visit(dep, by_id, visited, order)?;
        } else {
            warn!("Missing dependency '{}' for plugin '{}'", dep_id, manifest.id);
        }
    }

    visited.insert(manifest.id.clone(), true); // mark as done
    order.push(manifest.clone());
    Ok(())
}
