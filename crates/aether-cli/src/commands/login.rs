//! `aether login` — authenticate with the marketplace.
use anyhow::Result;
use tracing::info;

pub async fn run() -> Result<()> {
    println!("Open this URL in your browser to authenticate:");
    println!("  https://marketplace.aetherloader.dev/auth/github");
    println!();
    print!("Paste the token here: ");

    use std::io::{self, BufRead};
    let stdin = io::stdin();
    let token = stdin.lock().lines().next()
        .transpose()?
        .unwrap_or_default()
        .trim()
        .to_string();

    if token.is_empty() {
        anyhow::bail!("No token provided");
    }

    let config_dir = dirs::config_dir()
        .unwrap_or_default()
        .join("aether-cli");
    std::fs::create_dir_all(&config_dir)?;
    std::fs::write(config_dir.join("token"), &token)?;

    info!("Token saved");
    println!("Authenticated successfully!");
    Ok(())
}
