/// CEF FFI struct definitions.
///
/// These must EXACTLY match the CEF version used by the League of Legends client.
/// Current target: CEF ~91-95 (as of 2025/2026).
///
/// CRITICAL: Wrong struct layouts cause memory corruption. Verify against:
/// https://bitbucket.org/chromiumembedded/cef/src
use std::ffi::c_int;
use std::os::raw::{c_char, c_void};

/// CEF string type (UTF-16 on Windows)
#[repr(C)]
pub struct CefStringUtf16 {
    pub str_: *mut u16,
    pub length: usize,
    pub dtor: Option<unsafe extern "C" fn(*mut u16)>,
}

/// CEF base structure for reference counting
#[repr(C)]
pub struct CefBaseRefCounted {
    pub size: usize,
    pub add_ref: Option<unsafe extern "C" fn(*mut CefBaseRefCounted)>,
    pub release: Option<unsafe extern "C" fn(*mut CefBaseRefCounted) -> c_int>,
    pub has_one_ref: Option<unsafe extern "C" fn(*mut CefBaseRefCounted) -> c_int>,
    pub has_at_least_one_ref: Option<unsafe extern "C" fn(*mut CefBaseRefCounted) -> c_int>,
}

/// cef_main_args_t (Windows variant)
#[repr(C)]
pub struct CefMainArgs {
    pub instance: *mut c_void, // HINSTANCE
}

/// cef_settings_t (partial — only fields we need)
#[repr(C)]
pub struct CefSettings {
    pub size: usize,
    pub no_sandbox: c_int,
    pub browser_subprocess_path: CefStringUtf16,
    pub framework_dir_path: CefStringUtf16,
    pub main_bundle_path: CefStringUtf16,
    pub multi_threaded_message_loop: c_int,
    pub external_message_pump: c_int,
    pub windowless_rendering_enabled: c_int,
    pub command_line_args_disabled: c_int,
    pub cache_path: CefStringUtf16,
    pub root_cache_path: CefStringUtf16,
    pub user_data_path: CefStringUtf16,
    pub persist_session_cookies: c_int,
    pub persist_user_preferences: c_int,
    pub user_agent: CefStringUtf16,
    pub user_agent_product: CefStringUtf16,
    pub locale: CefStringUtf16,
    pub log_file: CefStringUtf16,
    pub log_severity: c_int,
    pub javascript_flags: CefStringUtf16,
    pub resources_dir_path: CefStringUtf16,
    pub locales_dir_path: CefStringUtf16,
    pub pack_loading_disabled: c_int,
    pub remote_debugging_port: c_int,  // <-- we use this to enable devtools
    // ... additional fields truncated
}

/// cef_app_t
#[repr(C)]
pub struct CefApp {
    pub base: CefBaseRefCounted,
    pub on_before_command_line_processing: Option<
        unsafe extern "C" fn(
            *mut CefApp,
            *const CefStringUtf16,
            *mut c_void, // CefCommandLine*
        ),
    >,
    pub on_register_custom_schemes: Option<
        unsafe extern "C" fn(*mut CefApp, *mut c_void),
    >,
    pub get_resource_bundle_handler: Option<
        unsafe extern "C" fn(*mut CefApp) -> *mut c_void,
    >,
    pub get_browser_process_handler: Option<
        unsafe extern "C" fn(*mut CefApp) -> *mut c_void,
    >,
    pub get_render_process_handler: Option<
        unsafe extern "C" fn(*mut CefApp) -> *mut CefRenderProcessHandler,
    >,
}

/// cef_render_process_handler_t
#[repr(C)]
pub struct CefRenderProcessHandler {
    pub base: CefBaseRefCounted,
    pub on_webkit_initialized: Option<unsafe extern "C" fn(*mut CefRenderProcessHandler)>,
    pub on_browser_created: Option<
        unsafe extern "C" fn(*mut CefRenderProcessHandler, *mut c_void, *mut c_void),
    >,
    pub on_browser_destroyed: Option<
        unsafe extern "C" fn(*mut CefRenderProcessHandler, *mut c_void),
    >,
    pub get_load_handler: Option<
        unsafe extern "C" fn(*mut CefRenderProcessHandler) -> *mut c_void,
    >,
    pub on_context_created: Option<
        unsafe extern "C" fn(
            *mut CefRenderProcessHandler,
            *mut c_void,     // CefBrowser*
            *mut c_void,     // CefFrame*
            *mut CefV8Context,
        ),
    >,
    pub on_context_released: Option<
        unsafe extern "C" fn(
            *mut CefRenderProcessHandler,
            *mut c_void,
            *mut c_void,
            *mut CefV8Context,
        ),
    >,
    // ... additional fields
}

/// cef_v8context_t
#[repr(C)]
pub struct CefV8Context {
    pub base: CefBaseRefCounted,
    pub get_task_runner: Option<unsafe extern "C" fn(*mut CefV8Context) -> *mut c_void>,
    pub is_valid: Option<unsafe extern "C" fn(*mut CefV8Context) -> c_int>,
    pub get_browser: Option<unsafe extern "C" fn(*mut CefV8Context) -> *mut c_void>,
    pub get_frame: Option<unsafe extern "C" fn(*mut CefV8Context) -> *mut c_void>,
    pub get_global: Option<unsafe extern "C" fn(*mut CefV8Context) -> *mut CefV8Value>,
    pub enter: Option<unsafe extern "C" fn(*mut CefV8Context) -> c_int>,
    pub exit: Option<unsafe extern "C" fn(*mut CefV8Context) -> c_int>,
    pub is_same: Option<
        unsafe extern "C" fn(*mut CefV8Context, *mut CefV8Context) -> c_int,
    >,
    pub eval: Option<
        unsafe extern "C" fn(
            *mut CefV8Context,
            *const CefStringUtf16,   // code
            *const CefStringUtf16,   // script_url
            c_int,                   // start_line
            *mut *mut CefV8Value,    // retval
            *mut *mut c_void,        // exception
        ) -> c_int,
    >,
}

/// cef_v8value_t
#[repr(C)]
pub struct CefV8Value {
    pub base: CefBaseRefCounted,
    pub is_valid: Option<unsafe extern "C" fn(*mut CefV8Value) -> c_int>,
    pub is_undefined: Option<unsafe extern "C" fn(*mut CefV8Value) -> c_int>,
    pub is_null: Option<unsafe extern "C" fn(*mut CefV8Value) -> c_int>,
    pub is_bool: Option<unsafe extern "C" fn(*mut CefV8Value) -> c_int>,
    pub is_int: Option<unsafe extern "C" fn(*mut CefV8Value) -> c_int>,
    pub is_uint: Option<unsafe extern "C" fn(*mut CefV8Value) -> c_int>,
    pub is_double: Option<unsafe extern "C" fn(*mut CefV8Value) -> c_int>,
    pub is_date: Option<unsafe extern "C" fn(*mut CefV8Value) -> c_int>,
    pub is_string: Option<unsafe extern "C" fn(*mut CefV8Value) -> c_int>,
    pub is_object: Option<unsafe extern "C" fn(*mut CefV8Value) -> c_int>,
    pub is_array: Option<unsafe extern "C" fn(*mut CefV8Value) -> c_int>,
    pub is_array_buffer: Option<unsafe extern "C" fn(*mut CefV8Value) -> c_int>,
    pub is_function: Option<unsafe extern "C" fn(*mut CefV8Value) -> c_int>,
    // ... value accessors and object methods truncated for brevity
    // Full implementation will add set_value_bykey, get_value_bykey etc.
}
