use std::ffi::{c_void, CString};
use std::path::PathBuf;
use anyhow::{Result, bail};
use windows::core::PCSTR;
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
use tracing::debug;

use super::Platform;
use crate::ipc::{IpcTransport, NamedPipeTransport};

pub struct WindowsPlatform;

impl Platform for WindowsPlatform {
    fn find_libcef(&self) -> Result<*mut c_void> {
        unsafe {
            let handle = GetModuleHandleA(PCSTR(b"libcef.dll\0".as_ptr()))
                .map_err(|e| anyhow::anyhow!("libcef.dll not found: {}", e))?;
            debug!("Found libcef.dll at {:?}", handle);
            Ok(handle.0 as *mut c_void)
        }
    }

    fn resolve_export(&self, module: *mut c_void, name: &str) -> Result<*mut c_void> {
        unsafe {
            use windows::Win32::Foundation::HMODULE;
            let module_handle = HMODULE(module as isize);
            let c_name = CString::new(name)?;
            let proc = GetProcAddress(module_handle, PCSTR(c_name.as_ptr() as *const u8))
                .ok_or_else(|| anyhow::anyhow!("Export '{}' not found", name))?;
            Ok(proc as *mut c_void)
        }
    }

    fn install_hooks(&self) -> Result<()> {
        crate::cef::hooks::install_hooks(self)
    }

    fn create_ipc_server(&self) -> Result<Box<dyn IpcTransport>> {
        Ok(Box::new(NamedPipeTransport::new(r"\\.\pipe\aether-loader")?))
    }

    fn get_plugins_dir(&self) -> PathBuf {
        let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
        PathBuf::from(appdata).join("AetherLoader").join("plugins")
    }

    fn get_config_dir(&self) -> PathBuf {
        let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
        PathBuf::from(appdata).join("AetherLoader")
    }
}
