import { defineConfig } from "vite";

export default defineConfig(({ mode }) => ({
  clearScreen: false,
  envPrefix: ["VITE_", "TAURI_"],
  server: {
    port: 1420,
    strictPort: true,
  },
  build: {
    target: "es2022",
    // Only embed the local desk in its own application bundle. Keep the
    // privileged workstation HTML and module graph out of that WebView.
    ...(mode === "survey"
      ? { outDir: "dist-survey", rollupOptions: { input: "survey.html" } }
      : {}),
  },
}));
