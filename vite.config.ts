// Vite: the main window (index.html) and the in-game widget (overlay.html) as two pages.
// Tauri serves the built files from dist/; in development `tauri dev` loads the dev server.
import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  // The running app locks its WebView2 profile under src-tauri/target (EBUSY); cargo watches the Rust code.
  server: { port: 1420, strictPort: true, watch: { ignored: ['**/src-tauri/**'] } },
  build: {
    target: 'es2022',
    outDir: 'dist',
    emptyOutDir: true,
    // The app's CSP does not allow data: fonts, so no font subset may be inlined as base64.
    assetsInlineLimit: (file) => (file.endsWith('.woff2') ? false : undefined),
    // One desktop bundle loaded from disk; splitting it would not make it faster.
    chunkSizeWarningLimit: 2000,
    rollupOptions: { input: { main: 'index.html', overlay: 'overlay.html' } },
  },
  test: { include: ['test/**/*.test.ts'] },
});
