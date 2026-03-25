/// CEF function hooks using the `retour` crate.
///
/// This is the heart of AetherLoader. We detour `cef_initialize` to inject
/// our custom CefRenderProcessHandler, which gives us OnContextCreated callbacks
/// where we inject the preload JavaScript bundle.
use std::ffi::c_void;
use std::os::raw::c_int;
use anyhow::Result;
use retour::static_detour;
use tracing::{debug, info, error};

use super::types::{CefMainArgs, CefSettings, CefApp, CefRenderProcessHandler, CefV8Context};
use crate::platform::Platform;

// Preload JS bundle embedded at compile time.
// Built from packages/preload by the build script.
const PRELOAD_JS: &str = include_str!(concat!(env!("OUT_DIR"), "/preload.js"));

static_detour! {
    static CefInitializeHook: unsafe extern "C" fn(
        *const CefMainArgs,
        *mut CefSettings,
        *mut CefApp,
        *mut c_void,
    ) -> c_int;
}

/// Install all CEF hooks. Called from platform::install_hooks().
pub fn install_hooks(platform: &dyn Platform) -> Result<()> {
    let libcef = platform.find_libcef()?;
    let cef_init_addr = platform.resolve_export(libcef, "cef_initialize")?;

    unsafe {
        CefInitializeHook
            .initialize(
                std::mem::transmute(cef_init_addr),
                detour_cef_initialize,
            )?
            .enable()?;
    }

    info!("CEF hooks installed successfully");
    Ok(())
}

unsafe extern "C" fn detour_cef_initialize(
    args: *const CefMainArgs,
    settings: *mut CefSettings,
    application: *mut CefApp,
    sandbox_info: *mut c_void,
) -> c_int {
    debug!("cef_initialize intercepted");

    // Enable remote debugging port for DevTools
    if !settings.is_null() {
        (*settings).remote_debugging_port = 8315;
    }

    // Wrap the original CefApp to inject our render process handler
    let wrapped = wrap_cef_app(application);

    CefInitializeHook.call(args, settings, wrapped, sandbox_info)
}

/// Wrap the original CefApp, injecting our custom GetRenderProcessHandler.
unsafe fn wrap_cef_app(original: *mut CefApp) -> *mut CefApp {
    if original.is_null() {
        // Create a minimal CefApp from scratch
        let app = Box::new(CefApp {
            base: std::mem::zeroed(),
            on_before_command_line_processing: None,
            on_register_custom_schemes: None,
            get_resource_bundle_handler: None,
            get_browser_process_handler: None,
            get_render_process_handler: Some(aether_get_render_process_handler),
        });
        return Box::into_raw(app);
    }

    // Patch the existing app's get_render_process_handler
    (*original).get_render_process_handler = Some(aether_get_render_process_handler);
    original
}

unsafe extern "C" fn aether_get_render_process_handler(
    _app: *mut CefApp,
) -> *mut CefRenderProcessHandler {
    // Return our custom render process handler
    let handler = Box::new(create_render_process_handler());
    Box::into_raw(handler)
}

fn create_render_process_handler() -> CefRenderProcessHandler {
    let mut handler: CefRenderProcessHandler = unsafe { std::mem::zeroed() };
    handler.on_context_created = Some(on_context_created);
    handler
}

unsafe extern "C" fn on_context_created(
    _handler: *mut CefRenderProcessHandler,
    _browser: *mut c_void,
    _frame: *mut c_void,
    context: *mut CefV8Context,
) {
    if context.is_null() {
        return;
    }

    debug!("V8 context created, injecting AetherLoader preload");

    // Enter V8 context
    if let Some(enter) = (*context).enter {
        if enter(context) == 0 {
            error!("Failed to enter V8 context");
            return;
        }
    }

    // Register native API (Aether global object)
    crate::cef::v8::inject_aether_api(context);

    // Execute preload bundle
    crate::cef::v8::execute_script(context, PRELOAD_JS, "aether://preload.js");

    // Exit V8 context
    if let Some(exit) = (*context).exit {
        exit(context);
    }
}
