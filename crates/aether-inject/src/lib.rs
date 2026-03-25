//! AetherLoader process injection.
//!
//! Provides platform-specific DLL injection into LeagueClientUx.exe.
use std::path::Path;
use anyhow::Result;

mod windows;

#[cfg(target_os = "macos")]
mod macos;

/// Platform-agnostic injector interface.
pub trait Injector: Send + Sync {
    /// Find the PID of the target process (LeagueClientUx.exe).
    fn find_target_process(&self) -> Result<u32>;

    /// Inject the DLL at the given path into the target process.
    fn inject(&self, pid: u32, dll_path: &Path) -> Result<()>;

    /// Unload the injected DLL from the process.
    fn eject(&self, pid: u32) -> Result<()>;
}

/// Create the appropriate injector for the current platform.
pub fn create_injector() -> Box<dyn Injector> {
    #[cfg(target_os = "windows")]
    { Box::new(windows::WindowsInjector) }

    #[cfg(target_os = "macos")]
    { Box::new(macos::MacosInjector) }
}
