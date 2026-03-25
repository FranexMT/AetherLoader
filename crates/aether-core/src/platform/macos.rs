// macOS platform stub — implementation planned for v2.0
use std::ffi::c_void;
use std::path::PathBuf;
use anyhow::{Result, bail};

use super::Platform;
use crate::ipc::IpcTransport;

pub struct MacosPlatform;

impl Platform for MacosPlatform {
    fn find_libcef(&self) -> Result<*mut c_void> {
        bail!("macOS support not yet implemented")
    }

    fn resolve_export(&self, _module: *mut c_void, _name: &str) -> Result<*mut c_void> {
        bail!("macOS support not yet implemented")
    }

    fn install_hooks(&self) -> Result<()> {
        bail!("macOS support not yet implemented")
    }

    fn create_ipc_server(&self) -> Result<Box<dyn IpcTransport>> {
        bail!("macOS support not yet implemented")
    }

    fn get_plugins_dir(&self) -> PathBuf {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Library/Application Support/AetherLoader/plugins")
    }

    fn get_config_dir(&self) -> PathBuf {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Library/Application Support/AetherLoader")
    }
}
