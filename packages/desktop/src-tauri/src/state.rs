use std::sync::Mutex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub auto_inject: bool,
    pub plugins_dir: String,
    pub remote_debugging_port: u16,
    pub theme: String,
    pub language: String,
    pub minimize_to_tray: bool,
    pub check_updates_on_start: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        let plugins_dir = dirs::data_dir()
            .map(|d| d.join("AetherLoader").join("plugins"))
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        Self {
            auto_inject: true,
            plugins_dir,
            remote_debugging_port: 8315,
            theme: "dark".into(),
            language: "en".into(),
            minimize_to_tray: true,
            check_updates_on_start: true,
        }
    }
}

#[derive(Debug, Default)]
pub struct AppState {
    pub settings: Mutex<AppSettings>,
    pub injection_status: Mutex<InjectionStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum InjectionStatus {
    #[default]
    Disconnected,
    Injecting,
    Connected,
    Error,
}
