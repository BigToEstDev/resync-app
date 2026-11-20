/// <reference types="vitest/config" />
import path from "node:path";
import process from "node:process";
import tailwindcss from "@tailwindcss/vite";
import { tanstackRouter } from "@tanstack/router-plugin/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [
    // Routes are files in src/routes; the plugin writes src/routeTree.gen.ts and splits the code per
    // route. It has to come before the react plugin
    tanstackRouter({ target: "react", autoCodeSplitting: true }),
    react(),
    tailwindcss(),
  ],

  resolve: {
    alias: {
      "@": path.resolve(import.meta.dirname, "./src"),
    },
  },

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 3. tell Vite to ignore watching the Rust side
      ignored: ["**/src-tauri/**", "**/crates/**", "**/target/**"],
    },
  },

  build: {
    // A desktop app: the bundle is read from the disk, not downloaded, so the web's 500 kB budget does
    // not apply. The warning still catches a jump in size
    chunkSizeWarningLimit: 1000,
  },

  // Unit tests: processors and the pieces of core/ - plain typescript, no dom needed
  test: {
    environment: "node",
    include: ["src/**/*.test.ts"],
  },
}));
