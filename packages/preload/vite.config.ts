import { defineConfig } from 'vite';

export default defineConfig({
  build: {
    lib: {
      entry: 'src/index.ts',
      name: '__aether_preload__',
      formats: ['iife'],
      fileName: () => 'preload.js',
    },
    outDir: 'dist',
    target: 'chrome91',
    minify: true,
    sourcemap: false,
    rollupOptions: {
      // Everything must be bundled — no external deps in CEF context
      external: [],
    },
  },
  resolve: {
    alias: {
      '@aether/types': '../types/src/index.d.ts',
    },
  },
});
