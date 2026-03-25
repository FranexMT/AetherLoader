/// Sandboxed filesystem API for plugins.
///
/// Each plugin can only access files within its own data directory:
/// <plugins_dir>/<plugin_id>/data/
use std::path::{Path, PathBuf};
use anyhow::{Result, bail};
use tracing::debug;

/// Resolve a plugin-relative path to an absolute sandboxed path.
/// Prevents path traversal attacks.
pub fn resolve_path(plugins_dir: &Path, plugin_id: &str, relative: &str) -> Result<PathBuf> {
    let base = plugins_dir.join(plugin_id).join("data");

    // Normalize the path and verify it stays within the sandbox
    let full = base.join(relative);
    let canonical_full = full.canonicalize().unwrap_or(full.clone());
    let canonical_base = base.canonicalize().unwrap_or(base.clone());

    if !canonical_full.starts_with(&canonical_base) {
        bail!("Path traversal detected: '{}' escapes plugin sandbox", relative);
    }

    Ok(full)
}

pub fn read_file(base: &Path, plugin_id: &str, path: &str) -> Result<String> {
    let resolved = resolve_path(base, plugin_id, path)?;
    debug!("Plugin {} reading: {:?}", plugin_id, resolved);
    Ok(std::fs::read_to_string(&resolved)?)
}

pub fn write_file(base: &Path, plugin_id: &str, path: &str, content: &str) -> Result<()> {
    let resolved = resolve_path(base, plugin_id, path)?;

    // Create parent directories if needed
    if let Some(parent) = resolved.parent() {
        std::fs::create_dir_all(parent)?;
    }

    debug!("Plugin {} writing: {:?}", plugin_id, resolved);
    Ok(std::fs::write(&resolved, content)?)
}

pub fn file_exists(base: &Path, plugin_id: &str, path: &str) -> Result<bool> {
    match resolve_path(base, plugin_id, path) {
        Ok(p) => Ok(p.exists()),
        Err(_) => Ok(false),
    }
}

pub fn read_dir(base: &Path, plugin_id: &str, path: &str) -> Result<Vec<String>> {
    let resolved = resolve_path(base, plugin_id, path)?;
    let entries = std::fs::read_dir(&resolved)?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    Ok(entries)
}
