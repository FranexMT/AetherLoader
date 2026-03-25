/// Plugin sandboxing via Web Workers.
///
/// Each plugin runs in a dedicated Web Worker with a restricted API surface.
/// Only permissions declared in manifest.json are exposed.
use super::lifecycle::Permission;

/// Sandbox policy for a plugin.
#[derive(Debug, Clone)]
pub struct SandboxPolicy {
    pub plugin_id: String,
    pub permissions: Vec<Permission>,
    pub use_worker: bool, // false only for dom:unrestricted plugins
}

impl SandboxPolicy {
    pub fn new(plugin_id: String, permissions: Vec<Permission>) -> Self {
        let use_worker = !permissions.contains(&Permission::DomUnrestricted);
        Self {
            plugin_id,
            permissions,
            use_worker,
        }
    }

    pub fn has_permission(&self, perm: &Permission) -> bool {
        self.permissions.contains(perm)
    }

    /// Generate the JS sandbox wrapper code for this plugin.
    pub fn generate_sandbox_js(&self) -> String {
        let perms_json = serde_json::to_string(&self.permissions).unwrap_or_default();
        format!(
            r#"
            (function createSandbox(pluginCode, policy) {{
                const allowedPerms = {perms_json};

                // Build restricted context with only allowed APIs
                const ctx = Object.create(null);
                ctx.meta = {{ id: '{plugin_id}' }};

                if (allowedPerms.includes('fs-read') || allowedPerms.includes('fs-write')) {{
                    ctx.fs = Aether._native.fs;
                }}
                if (allowedPerms.includes('lcu-read') || allowedPerms.includes('lcu-write')) {{
                    ctx.lcu = Aether._native.lcu;
                }}
                ctx.events = Aether._native.events;
                ctx.datastore = Aether._native.datastore;
                ctx.log = Aether._native.log;

                if (allowedPerms.includes('rcp-hook')) {{
                    ctx.rcp = Aether._native.rcp;
                }}
                if (allowedPerms.includes('devtools')) {{
                    ctx.devtools = Aether._native.devtools;
                }}

                return ctx;
            }})
            "#,
            perms_json = perms_json,
            plugin_id = self.plugin_id,
        )
    }
}
