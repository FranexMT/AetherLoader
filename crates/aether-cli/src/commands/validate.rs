//! `aether validate` — lint and sandbox compatibility check.
use anyhow::{Result, bail};
use tracing::info;

pub async fn run() -> Result<()> {
    info!("Validating plugin...");
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    // 1. Check manifest exists and is valid
    let manifest_path = std::path::PathBuf::from("manifest.json");
    if !manifest_path.exists() {
        bail!("No manifest.json found");
    }

    let manifest_str = std::fs::read_to_string(&manifest_path)?;
    let manifest: serde_json::Value = serde_json::from_str(&manifest_str)
        .map_err(|e| anyhow::anyhow!("Invalid manifest.json: {}", e))?;

    // Required fields
    for field in &["id", "name", "version", "entry"] {
        if manifest[field].is_null() {
            errors.push(format!("Missing required field: '{}'", field));
        }
    }

    // Validate semver
    if let Some(version) = manifest["version"].as_str() {
        if semver::Version::parse(version).is_err() {
            errors.push(format!("Invalid semver version: '{}'", version));
        }
    }

    // Check plugin ID format
    if let Some(id) = manifest["id"].as_str() {
        if !id.contains('.') {
            warnings.push(format!(
                "Plugin ID '{}' should use reverse-domain notation (e.g. 'com.author.plugin-name')",
                id
            ));
        }
    }

    // Check permissions
    if let Some(perms) = manifest["permissions"].as_array() {
        let dangerous = ["dom:unrestricted", "network", "fs:write"];
        for perm in perms {
            if let Some(p) = perm.as_str() {
                if dangerous.contains(&p) {
                    warnings.push(format!(
                        "Permission '{}' is flagged as sensitive in the marketplace",
                        p
                    ));
                }
            }
        }
    }

    // 2. Check bundle size (if already built)
    let bundle = std::path::PathBuf::from("dist/index.js");
    if bundle.exists() {
        let size = std::fs::metadata(&bundle)?.len();
        let size_mb = size as f64 / 1_048_576.0;
        if size_mb > 5.0 {
            errors.push(format!("Bundle size {:.1}MB exceeds 5MB limit", size_mb));
        } else {
            info!("Bundle size: {:.1}KB", size as f64 / 1024.0);
        }
    }

    // Report results
    for w in &warnings {
        println!("  WARNING: {}", w);
    }
    for e in &errors {
        println!("  ERROR: {}", e);
    }

    if !errors.is_empty() {
        bail!("Validation failed with {} error(s)", errors.len());
    }

    println!("Validation passed{}",
        if warnings.is_empty() { ".".to_string() }
        else { format!(" ({} warning(s))", warnings.len()) }
    );
    Ok(())
}
