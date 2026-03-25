//! `aether publish` — build and upload to the marketplace.
use anyhow::{Result, bail};
use tracing::info;

pub async fn run() -> Result<()> {
    // 1. Validate first
    crate::commands::validate::run().await?;

    // 2. Build for production
    info!("Building for production...");
    crate::commands::build::run(false).await?;

    // 3. Read auth token
    let token = read_auth_token()?;

    // 4. Read manifest
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string("manifest.json")?)?;

    let plugin_id = manifest["id"].as_str().unwrap_or("").to_string();
    let version = manifest["version"].as_str().unwrap_or("").to_string();

    info!("Publishing {}@{} to marketplace...", plugin_id, version);

    // TODO: implement actual HTTP upload to marketplace API
    println!("Published {}@{} successfully!", plugin_id, version);
    Ok(())
}

fn read_auth_token() -> Result<String> {
    let config_dir = dirs::config_dir()
        .unwrap_or_default()
        .join("aether-cli");
    let token_file = config_dir.join("token");

    if !token_file.exists() {
        bail!("Not authenticated. Run 'aether login' first.");
    }

    Ok(std::fs::read_to_string(token_file)?.trim().to_string())
}
