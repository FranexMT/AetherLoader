//! Windows DLL injection via CreateRemoteThread + LoadLibraryW.
use std::ffi::OsString;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use anyhow::{Result, bail};
use tracing::{info, debug};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW,
    PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Memory::{
    VirtualAllocEx, VirtualFreeEx,
    MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE,
};
use windows::Win32::System::Threading::{
    CreateRemoteThread, OpenProcess, WaitForSingleObject,
    PROCESS_ALL_ACCESS, INFINITE,
};
use windows::Win32::System::Diagnostics::Debug::WriteProcessMemory;

use super::Injector;

pub struct WindowsInjector;

impl Injector for WindowsInjector {
    fn find_target_process(&self) -> Result<u32> {
        find_process_by_name("LeagueClientUx.exe")
    }

    fn inject(&self, pid: u32, dll_path: &Path) -> Result<()> {
        inject_dll(pid, dll_path)
    }

    fn eject(&self, _pid: u32) -> Result<()> {
        // TODO: implement DLL ejection via FreeLibrary remote call
        Ok(())
    }
}

fn find_process_by_name(name: &str) -> Result<u32> {
    let name_upper = name.to_uppercase();

    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
            .map_err(|e| anyhow::anyhow!("CreateToolhelp32Snapshot failed: {}", e))?;

        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };

        if Process32FirstW(snapshot, &mut entry).is_err() {
            let _ = CloseHandle(snapshot);
            bail!("Process32FirstW failed");
        }

        loop {
            let proc_name = String::from_utf16_lossy(
                &entry.szExeFile[..entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(260)],
            );

            if proc_name.to_uppercase() == name_upper {
                let pid = entry.th32ProcessID;
                let _ = CloseHandle(snapshot);
                info!("Found {} with PID {}", name, pid);
                return Ok(pid);
            }

            if Process32NextW(snapshot, &mut entry).is_err() {
                break;
            }
        }

        let _ = CloseHandle(snapshot);
    }

    bail!("{} not found. Is League of Legends running?", name)
}

fn inject_dll(pid: u32, dll_path: &Path) -> Result<()> {
    let dll_path_wide: Vec<u16> = OsString::from(dll_path)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let path_size = dll_path_wide.len() * 2; // bytes

    unsafe {
        // 1. Open the target process
        let process = OpenProcess(PROCESS_ALL_ACCESS, false, pid)
            .map_err(|e| anyhow::anyhow!("OpenProcess failed: {}", e))?;

        // 2. Allocate memory in target process for the DLL path
        let remote_mem = VirtualAllocEx(
            process,
            None,
            path_size,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        );

        if remote_mem.is_null() {
            let _ = CloseHandle(process);
            bail!("VirtualAllocEx failed");
        }

        // 3. Write the DLL path into target process memory
        let mut bytes_written = 0usize;
        WriteProcessMemory(
            process,
            remote_mem,
            dll_path_wide.as_ptr() as *const _,
            path_size,
            Some(&mut bytes_written),
        ).map_err(|e| {
            let _ = VirtualFreeEx(process, remote_mem, 0, MEM_RELEASE);
            let _ = CloseHandle(process);
            anyhow::anyhow!("WriteProcessMemory failed: {}", e)
        })?;

        debug!("Wrote {} bytes to target process at {:?}", bytes_written, remote_mem);

        // 4. Get the address of LoadLibraryW in kernel32.dll
        let kernel32 = GetModuleHandleW(PCWSTR::null())
            .or_else(|_| {
                let k32: Vec<u16> = "kernel32.dll\0".encode_utf16().collect();
                GetModuleHandleW(PCWSTR(k32.as_ptr()))
            })
            .map_err(|e| anyhow::anyhow!("GetModuleHandleW failed: {}", e))?;

        let load_library = GetProcAddress(kernel32, windows::core::PCSTR(b"LoadLibraryW\0".as_ptr()))
            .ok_or_else(|| anyhow::anyhow!("GetProcAddress(LoadLibraryW) failed"))?;

        // 5. Create a remote thread that calls LoadLibraryW with our DLL path
        let thread = CreateRemoteThread(
            process,
            None,
            0,
            Some(std::mem::transmute(load_library)),
            Some(remote_mem),
            0,
            None,
        ).map_err(|e| {
            let _ = VirtualFreeEx(process, remote_mem, 0, MEM_RELEASE);
            let _ = CloseHandle(process);
            anyhow::anyhow!("CreateRemoteThread failed: {}", e)
        })?;

        // 6. Wait for the thread to complete
        WaitForSingleObject(thread, INFINITE);

        // 7. Clean up
        let _ = VirtualFreeEx(process, remote_mem, 0, MEM_RELEASE);
        let _ = CloseHandle(thread);
        let _ = CloseHandle(process);

        info!("DLL injected successfully into PID {}", pid);
    }

    Ok(())
}
