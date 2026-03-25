use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

pub const PIPE_NAME: &str = r"\\.\pipe\aether-loader";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum IpcMessage {
    /// Reload all plugins
    ReloadPlugins,
    /// Hot-reload a specific plugin bundle
    HotReload {
        plugin_id: String,
        bundle_path: String,
    },
    /// Enable or disable a plugin
    SetPluginEnabled {
        plugin_id: String,
        enabled: bool,
    },
    /// Status update from injected DLL to desktop app
    Status {
        plugins_loaded: usize,
        injection_ok: bool,
    },
    /// Log message from injected context
    Log {
        level: String,
        message: String,
        plugin_id: Option<String>,
    },
}

pub trait IpcTransport: Send + Sync {
    fn send(&self, msg: &IpcMessage) -> Result<()>;
    fn recv(&self) -> Result<IpcMessage>;
}

// ─── Windows Named Pipe Implementation ───────────────────────────────────────

#[cfg(target_os = "windows")]
mod windows_impl {
    use super::*;
    use std::ffi::OsStr;
    use std::io::{Read, Write};
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, ReadFile, WriteFile, FILE_FLAG_OVERLAPPED, FILE_SHARE_NONE,
        OPEN_EXISTING,
    };
    use windows::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_ACCESS_DUPLEX,
        PIPE_READMODE_BYTE, PIPE_TYPE_BYTE, PIPE_WAIT,
    };
    use windows::Win32::System::IO::OVERLAPPED;

    fn wide_null(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    /// Server side — DLL creates the named pipe and listens for desktop app connections
    pub struct PipeServer {
        handle: Arc<Mutex<HANDLE>>,
    }

    impl PipeServer {
        pub fn create(pipe_name: &str) -> Result<Self> {
            let wide = wide_null(pipe_name);
            // SAFETY: Windows API call with valid wide string
            let handle = unsafe {
                CreateNamedPipeW(
                    PCWSTR(wide.as_ptr()),
                    PIPE_ACCESS_DUPLEX,
                    PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                    1,       // max instances
                    4096,    // out buffer size
                    4096,    // in buffer size
                    0,       // default timeout
                    None,    // security attributes
                )
            };

            if handle == INVALID_HANDLE_VALUE {
                anyhow::bail!("CreateNamedPipe failed");
            }

            // Block until client connects
            // SAFETY: handle is valid
            unsafe {
                ConnectNamedPipe(handle, None).ok().context("ConnectNamedPipe failed")?;
            }

            Ok(Self {
                handle: Arc::new(Mutex::new(handle)),
            })
        }
    }

    impl Drop for PipeServer {
        fn drop(&mut self) {
            if let Ok(h) = self.handle.lock() {
                // SAFETY: handle is valid and we own it
                unsafe {
                    let _ = DisconnectNamedPipe(*h);
                    let _ = CloseHandle(*h);
                }
            }
        }
    }

    impl IpcTransport for PipeServer {
        fn send(&self, msg: &IpcMessage) -> Result<()> {
            let mut json = serde_json::to_string(msg).context("serialize IpcMessage")?;
            json.push('\n');
            let bytes = json.as_bytes();
            let handle = self.handle.lock().unwrap();
            let mut written = 0u32;
            // SAFETY: handle is valid, bytes pointer and length are valid
            unsafe {
                WriteFile(*handle, Some(bytes), Some(&mut written), None)
                    .ok()
                    .context("WriteFile on named pipe")?;
            }
            Ok(())
        }

        fn recv(&self) -> Result<IpcMessage> {
            let handle = self.handle.lock().unwrap();
            let mut buf = [0u8; 4096];
            let mut read = 0u32;
            // SAFETY: handle is valid, buf is valid
            unsafe {
                ReadFile(*handle, Some(&mut buf), Some(&mut read), None)
                    .ok()
                    .context("ReadFile on named pipe")?;
            }
            let s = std::str::from_utf8(&buf[..read as usize]).context("UTF-8 decode")?;
            serde_json::from_str(s.trim()).context("deserialize IpcMessage")
        }
    }

    /// Client side — desktop app connects to the DLL's named pipe
    pub struct PipeClient {
        handle: Arc<Mutex<HANDLE>>,
    }

    impl PipeClient {
        pub fn connect(pipe_name: &str) -> Result<Self> {
            let wide = wide_null(pipe_name);
            // SAFETY: valid wide null-terminated string
            let handle = unsafe {
                CreateFileW(
                    PCWSTR(wide.as_ptr()),
                    0x40000000 | 0x80000000, // GENERIC_READ | GENERIC_WRITE
                    FILE_SHARE_NONE,
                    None,
                    OPEN_EXISTING,
                    windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(0),
                    None,
                )
                .context("CreateFile for named pipe")?
            };

            Ok(Self {
                handle: Arc::new(Mutex::new(handle)),
            })
        }
    }

    impl Drop for PipeClient {
        fn drop(&mut self) {
            if let Ok(h) = self.handle.lock() {
                // SAFETY: handle is valid
                unsafe { let _ = CloseHandle(*h); }
            }
        }
    }

    impl IpcTransport for PipeClient {
        fn send(&self, msg: &IpcMessage) -> Result<()> {
            let mut json = serde_json::to_string(msg).context("serialize IpcMessage")?;
            json.push('\n');
            let bytes = json.as_bytes();
            let handle = self.handle.lock().unwrap();
            let mut written = 0u32;
            // SAFETY: handle is valid
            unsafe {
                WriteFile(*handle, Some(bytes), Some(&mut written), None)
                    .ok()
                    .context("WriteFile on pipe client")?;
            }
            Ok(())
        }

        fn recv(&self) -> Result<IpcMessage> {
            let handle = self.handle.lock().unwrap();
            let mut buf = [0u8; 4096];
            let mut read = 0u32;
            // SAFETY: handle is valid
            unsafe {
                ReadFile(*handle, Some(&mut buf), Some(&mut read), None)
                    .ok()
                    .context("ReadFile on pipe client")?;
            }
            let s = std::str::from_utf8(&buf[..read as usize]).context("UTF-8 decode")?;
            serde_json::from_str(s.trim()).context("deserialize IpcMessage")
        }
    }
}

#[cfg(target_os = "windows")]
pub use windows_impl::{PipeClient, PipeServer};

// ─── Stub for non-Windows ─────────────────────────────────────────────────────

#[cfg(not(target_os = "windows"))]
pub struct PipeServer;
#[cfg(not(target_os = "windows"))]
pub struct PipeClient;

#[cfg(not(target_os = "windows"))]
impl PipeServer {
    pub fn create(_pipe_name: &str) -> Result<Self> {
        anyhow::bail!("Named pipes are only supported on Windows")
    }
}
#[cfg(not(target_os = "windows"))]
impl IpcTransport for PipeServer {
    fn send(&self, _msg: &IpcMessage) -> Result<()> { anyhow::bail!("not supported") }
    fn recv(&self) -> Result<IpcMessage> { anyhow::bail!("not supported") }
}

#[cfg(not(target_os = "windows"))]
impl PipeClient {
    pub fn connect(_pipe_name: &str) -> Result<Self> {
        anyhow::bail!("Named pipes are only supported on Windows")
    }
}
#[cfg(not(target_os = "windows"))]
impl IpcTransport for PipeClient {
    fn send(&self, _msg: &IpcMessage) -> Result<()> { anyhow::bail!("not supported") }
    fn recv(&self) -> Result<IpcMessage> { anyhow::bail!("not supported") }
}
