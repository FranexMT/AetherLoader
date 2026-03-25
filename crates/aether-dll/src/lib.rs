//! AetherLoader injected DLL.
//!
//! This is the DLL that gets injected into LeagueClientUx.exe.
//! DllMain spawns an init thread to avoid loader lock.
#![cfg(target_os = "windows")]

use std::ffi::c_void;
use windows::Win32::Foundation::{BOOL, HINSTANCE, TRUE};
use windows::Win32::System::LibraryLoader::DisableThreadLibraryCalls;
use windows::Win32::System::SystemServices::{
    DLL_PROCESS_ATTACH, DLL_PROCESS_DETACH,
};

mod entry;

#[no_mangle]
unsafe extern "system" fn DllMain(
    hinst: HINSTANCE,
    reason: u32,
    _reserved: *mut c_void,
) -> BOOL {
    match reason {
        DLL_PROCESS_ATTACH => {
            // Disable DLL_THREAD_ATTACH/DETACH to reduce overhead
            let _ = DisableThreadLibraryCalls(hinst);

            // Spawn initialization in a new thread to avoid loader lock deadlock
            std::thread::spawn(entry::initialize);

            TRUE
        }
        DLL_PROCESS_DETACH => {
            entry::shutdown();
            TRUE
        }
        _ => TRUE,
    }
}
