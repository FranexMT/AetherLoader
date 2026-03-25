//! `aether build` — compile TypeScript plugin to bundled JS.
use anyhow::{Result, bail};
use std::path::PathBuf;
use tracing::info;

pub async fn run(watch: bool) -> Result<()> {
    // Verify we're in a plugin directory (has manifest.json)
    let manifest_path = PathBuf::from("manifest.json");
    if !manifest_path.exists() {
        bail!("No manifest.json found. Are you in a plugin directory?");
    }

    // Read manifest to get entry point
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&manifest_path)?)?;

    let entry = manifest["entry"]
        .as_str()
        .unwrap_or("src/index.ts");

    info!("Building plugin from entry: {}", entry);

    // Call esbuild via npx/bunx
    let mut cmd = std::process::Command::new("npx");
    cmd.args([
        "esbuild",
        entry,
        "--bundle",
        "--format=iife",
        "--global-name=__aether_plugin__",
        "--target=chrome91",
        "--external:@aether/sdk",
        "--outfile=dist/index.js",
    ]);

    if watch {
        cmd.arg("--watch");
        cmd.arg("--sourcemap=inline");
        info!("Starting watch mode...");
    } else {
        cmd.arg("--minify");
    }

    let status = cmd.status()?;
    if !status.success() {
        bail!("esbuild failed");
    }

    if !watch {
        println!("Build successful: dist/index.js");
    }

    Ok(())
}
