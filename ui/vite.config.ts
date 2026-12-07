import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";
import tailwindcss from '@tailwindcss/vite'
import { fileURLToPath } from "node:url";

const host = process.env.TAURI_DEV_HOST

export default defineConfig({
  clearScreen: false,
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: {
      // Lib local em fonte TS (sem build) — ver ui/packages/context-menu/README.md.
      "@openlights/context-menu": fileURLToPath(
        new URL("./packages/context-menu/src/index.ts", import.meta.url),
      ),
    },
  },
  server: {
    port: 5174,
    strictPort: true,
    host: host || false,
    hmr: host ? {
      protocol: "ws",
      host,
      port:1421
    } : undefined,
    watch: {
      ignored:["**/packages/**", "**/apps/**"]
    }
  },
  envPrefix: ["VITE_", "TAURI_ENV_*"],
  build: {
    outDir: "dist", emptyOutDir: true,
    target:
          process.env.TAURI_ENV_PLATFORM == 'windows'
            ? 'chrome105'
            : 'safari13',
        // don't minify for debug builds
        minify: !process.env.TAURI_ENV_DEBUG,
        // produce sourcemaps for debug builds
        sourcemap: !!process.env.TAURI_ENV_DEBUG,
  },
  test: { environment: "jsdom", setupFiles: ["src/test-setup.ts"] },
});
