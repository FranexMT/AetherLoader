use std::path::PathBuf;
use anyhow::Result;
use crate::ipc::IpcTransport;

pub trait Platform: Send + Sync {
    /// Find the loaded libcef module handle.
    fn find_libcef(&self) -> Result<*mut std::ffi::c_void>;

    /// Resolve an exported symbol from a loaded module.
    fn resolve_export(
        &self,
        module: *mut std::ffi::c_void,
        name: &str,
    ) -> Result<*mut std::ffi::c_void>;

    /// Install CEF function hooks.
    fn install_hooks(&self) -> Result<()>;

    /// Create the IPC server for communicating with the desktop app.
    fn create_ipc_server(&self) -> Result<Box<dyn IpcTransport>>;

    /// Directory where plugins are stored.
    fn get_plugins_dir(&self) -> PathBuf;

    /// Directory for AetherLoader config and data.
    fn get_config_dir(&self) -> PathBuf;
}

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "macos")]
mod macos;

pub fn create_platform() -> Box<dyn Platform> {
    #[cfg(target_os = "windows")]
    { Box::new(windows::WindowsPlatform) }

    #[cfg(target_os = "macos")]
    { Box::new(macos::MacosPlatform) }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    compile_error!("AetherLoader only supports Windows and macOS")
}
