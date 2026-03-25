/// LCU (League Client Update) API bridge.
///
/// Provides HTTP REST and WebSocket access to the LCU API.
/// Automatically discovers the LCU port and auth token from the lockfile.
use anyhow::{Result, bail};
use std::path::PathBuf;
use tracing::{info, debug, warn};

/// LCU connection credentials read from the lockfile.
#[derive(Debug, Clone)]
pub struct LcuCredentials {
    pub port: u16,
    pub token: String,
    pub pid: u32,
}

/// Read LCU credentials from the lockfile.
/// The lockfile is at: C:\Riot Games\League of Legends\lockfile (Windows)
pub fn read_lockfile() -> Result<LcuCredentials> {
    let lockfile_path = find_lockfile()?;
    let content = std::fs::read_to_string(&lockfile_path)?;

    // Format: LeagueClient:<pid>:<port>:<token>:<protocol>
    let parts: Vec<&str> = content.split(':').collect();
    if parts.len() < 4 {
        bail!("Invalid lockfile format");
    }

    Ok(LcuCredentials {
        pid: parts[1].parse()?,
        port: parts[2].parse()?,
        token: parts[3].to_string(),
    })
}

fn find_lockfile() -> Result<PathBuf> {
    // Common LoL install paths on Windows
    let candidates = [
        r"C:\Riot Games\League of Legends\lockfile",
        r"D:\Riot Games\League of Legends\lockfile",
    ];

    for path in &candidates {
        let p = PathBuf::from(path);
        if p.exists() {
            debug!("Found lockfile at: {}", path);
            return Ok(p);
        }
    }

    // Try reading from process environment (the client sets RIOT_CLIENT_APP_PORT etc.)
    if let Ok(port) = std::env::var("RIOT_CLIENT_APP_PORT") {
        // Alternative detection via environment
        debug!("Found LCU port via env: {}", port);
    }

    bail!("League Client lockfile not found. Is the client running?")
}

/// Make an HTTP request to the LCU REST API.
pub fn lcu_request(
    creds: &LcuCredentials,
    method: &str,
    endpoint: &str,
    body: Option<&str>,
) -> Result<String> {
    // The LCU API uses HTTPS with a self-signed cert
    // URL format: https://riot:<token>@127.0.0.1:<port>/endpoint
    let url = format!("https://127.0.0.1:{}{}", creds.port, endpoint);
    debug!("LCU request: {} {}", method, url);

    // TODO: implement with reqwest or ureq in a tokio context
    // For now this is a stub
    Ok(String::new())
}

/// Subscribe to LCU WebSocket events.
/// The LCU WebSocket is at: wss://riot:<token>@127.0.0.1:<port>/
pub fn lcu_subscribe(
    creds: &LcuCredentials,
    event_path: &str,
    callback: impl Fn(serde_json::Value) + Send + 'static,
) -> Result<()> {
    info!("Subscribing to LCU event: {}", event_path);
    // TODO: implement WebSocket subscription
    Ok(())
}
