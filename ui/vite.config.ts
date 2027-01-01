import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// The page is served from a custom protocol with relative paths: one JS, one CSS, the font inlined into the CSS.
export default defineConfig(({ command, mode }) => ({
  base: "./",
  plugins: [react()],
  define: { __DEMO__: JSON.stringify(command === "serve" || mode === "demo") },
  build: {
    target: "safari15",
    cssCodeSplit: false,
    assetsInlineLimit: 1_000_000,
    chunkSizeWarningLimit: 2000,
    rollupOptions: { output: { codeSplitting: false, entryFileNames: "assets/app.js", assetFileNames: "assets/app[extname]" } },
  },
}));
