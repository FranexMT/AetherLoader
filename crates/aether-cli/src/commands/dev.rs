//! `aether dev` — watch mode with hot-reload.
use anyhow::{Result, bail};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use notify::{Watcher, RecursiveMode, Event};
use tracing::{info, debug};

pub async fn run() -> Result<()> {
    if !PathBuf::from("manifest.json").exists() {
        bail!("No manifest.json found. Are you in a plugin directory?");
    }

    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string("manifest.json")?)?;
    let plugin_id = manifest["id"].as_str().unwrap_or("unknown").to_string();

    info!("Starting dev mode for plugin: {}", plugin_id);
    info!("Watching src/ for changes...");

    // Initial build
    crate::commands::build::run(false).await?;

    // Watch for changes
    let (tx, rx) = std::sync::mpsc::channel();
    let mut watcher = notify::recommended_watcher(move |res: Result<Event, _>| {
        if let Ok(event) = res {
            let _ = tx.send(event);
        }
    })?;

    watcher.watch(PathBuf::from("src").as_path(), RecursiveMode::Recursive)?;

    println!("Watching for changes. Press Ctrl+C to stop.");

    for event in rx {
        debug!("File change detected: {:?}", event.kind);

        // Debounce — wait a bit for multiple rapid saves
        std::thread::sleep(Duration::from_millis(100));

        // Rebuild
        match crate::commands::build::run(false).await {
            Ok(_) => {
                info!("Rebuilt successfully, hot-reloading plugin...");
                signal_hot_reload(&plugin_id).await;
            }
            Err(e) => {
                eprintln!("Build error: {}", e);
            }
        }
    }

    Ok(())
}

/// Signal the injected AetherLoader to hot-reload this plugin.
async fn signal_hot_reload(plugin_id: &str) {
    let bundle_path = std::env::current_dir()
        .map(|p| p.join("dist/index.js").to_string_lossy().to_string())
        .unwrap_or_default();

    // Connect to AetherLoader named pipe and send hot_reload message
    let msg = serde_json::json!({
        "type": "hot_reload",
        "plugin_id": plugin_id,
        "bundle_path": bundle_path,
    });

    // TODO: implement named pipe client connection
    debug!("Would signal hot-reload: {}", msg);
}
