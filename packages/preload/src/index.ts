/**
 * AetherLoader Preload Script
 *
 * This script is injected into the League Client's V8 context by the Rust core.
 * It sets up the plugin module loader, API bridge, and sandbox system.
 */
import { ModuleLoader } from './module-loader';
import { setupApiBridge } from './api-bridge';

// Initialize the preload system
async function main() {
  try {
    // 1. Set up the JS-side API bridge (wraps Aether._native)
    setupApiBridge();

    // 2. Wait for the client UI to be ready
    await waitForClientReady();

    // 3. Load all enabled plugins
    const loader = new ModuleLoader();
    await loader.loadAll();

    // 4. Signal that AetherLoader is ready
    (window as any).Aether?.events?.emit('aether:ready');

    console.log('[AetherLoader] Ready — plugins loaded');
  } catch (err) {
    console.error('[AetherLoader] Fatal initialization error:', err);
  }
}

function waitForClientReady(): Promise<void> {
  return new Promise((resolve) => {
    if (document.readyState === 'complete') {
      resolve();
    } else {
      window.addEventListener('load', () => resolve(), { once: true });
    }
  });
}

main();
