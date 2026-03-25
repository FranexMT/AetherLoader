import { defineConfig } from 'vite';
import solid from 'vite-plugin-solid';
import { resolve } from 'path';

// Tauri expects a fixed port in dev mode
const TAURI_PORT = 1420;

export default defineConfig({
  plugins: [solid()],

  clearScreen: false,

  server: {
    port: TAURI_PORT,
    strictPort: true,
    watch: {
      // Let Tauri handle its own file watching
      ignored: ['**/src-tauri/**'],
    },
  },

  build: {
    target: ['es2020', 'chrome105'],
    minify: !process.env.TAURI_DEBUG ? 'esbuild' : false,
    sourcemap: !!process.env.TAURI_DEBUG,
  },

  resolve: {
    alias: {
      '~': resolve(__dirname, 'src'),
      '@aether/types': resolve(__dirname, '../types/src/index.d.ts'),
      '@aether/sdk': resolve(__dirname, '../sdk/src/index.ts'),
    },
  },

  envPrefix: ['VITE_', 'TAURI_'],
});
