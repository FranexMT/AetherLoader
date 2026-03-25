use std::path::PathBuf;
use std::process::Command;

fn main() {
    // Rerun if preload source changes
    println!("cargo:rerun-if-changed=../../packages/preload/src");
    println!("cargo:rerun-if-changed=../../packages/preload/package.json");

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let preload_dist = PathBuf::from("../../packages/preload/dist/preload.js");

    // If preload is already built (e.g. in CI), just copy it
    if preload_dist.exists() {
        let dest = out_dir.join("preload.js");
        std::fs::copy(&preload_dist, &dest).expect("Failed to copy preload.js");
        println!("cargo:rustc-env=PRELOAD_JS_PATH={}", dest.display());
        return;
    }

    // Try to build preload with pnpm
    let workspace_root = PathBuf::from("../../");
    let status = Command::new("pnpm")
        .arg("--filter")
        .arg("@aether/preload")
        .arg("build")
        .current_dir(&workspace_root)
        .status();

    match status {
        Ok(s) if s.success() => {
            let dest = out_dir.join("preload.js");
            if preload_dist.exists() {
                std::fs::copy(&preload_dist, &dest).expect("Failed to copy preload.js");
            } else {
                // Fallback: write a minimal preload stub so the build succeeds
                std::fs::write(&dest, minimal_preload_stub())
                    .expect("Failed to write preload stub");
            }
            println!("cargo:rustc-env=PRELOAD_JS_PATH={}", dest.display());
        }
        _ => {
            // pnpm not available (e.g. cross-compilation env): write stub
            let dest = out_dir.join("preload.js");
            std::fs::write(&dest, minimal_preload_stub())
                .expect("Failed to write preload stub");
            println!("cargo:warning=pnpm not found; using minimal preload stub");
            println!("cargo:rustc-env=PRELOAD_JS_PATH={}", dest.display());
        }
    }
}

fn minimal_preload_stub() -> &'static str {
    r#"// AetherLoader preload stub — replace with built packages/preload/dist/preload.js
(function() {
  'use strict';
  console.log('[AetherLoader] preload stub loaded — run pnpm build:preload to get the real version');
})();
"#
}
