/// V8 context manipulation — injecting APIs and executing scripts.
use std::ffi::c_void;
use tracing::{debug, error};

use super::types::CefV8Context;

/// Inject the global `Aether` object with all native API sub-objects.
pub unsafe fn inject_aether_api(context: *mut CefV8Context) {
    debug!("Injecting Aether native API object");

    // We create the Aether object by executing setup JS that
    // calls back to our registered C++ native functions.
    // The actual C++ -> JS bridge for each API module is registered
    // via cef_v8value_create_function with a CefV8Handler.
    //
    // For now, scaffold the global object via JS evaluation.
    let setup_js = r#"
        globalThis.__AetherNative = globalThis.__AetherNative || {};
        globalThis.Aether = {
            version: '0.1.0',
            _native: globalThis.__AetherNative,
            fs: {},
            lcu: {},
            events: {},
            datastore: {},
            rcp: {},
            devtools: {},
        };
    "#;

    execute_script(context, setup_js, "aether://setup.js");
}

/// Execute a JavaScript string in the given V8 context.
pub unsafe fn execute_script(
    context: *mut CefV8Context,
    code: &str,
    url: &str,
) {
    if context.is_null() {
        return;
    }

    if let Some(eval_fn) = (*context).eval {
        // Convert Rust strings to CEF UTF-16 strings
        let code_utf16: Vec<u16> = code.encode_utf16().collect();
        let url_utf16: Vec<u16> = url.encode_utf16().collect();

        let cef_code = super::types::CefStringUtf16 {
            str_: code_utf16.as_ptr() as *mut u16,
            length: code_utf16.len(),
            dtor: None,
        };

        let cef_url = super::types::CefStringUtf16 {
            str_: url_utf16.as_ptr() as *mut u16,
            length: url_utf16.len(),
            dtor: None,
        };

        let mut retval: *mut super::types::CefV8Value = std::ptr::null_mut();
        let mut exception: *mut c_void = std::ptr::null_mut();

        let result = eval_fn(
            context,
            &cef_code,
            &cef_url,
            1, // start line
            &mut retval,
            &mut exception,
        );

        if result == 0 {
            error!("Script execution failed: {}", url);
        } else {
            debug!("Script executed successfully: {}", url);
        }
    }
}
