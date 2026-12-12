import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";

// Tauri için: sabit port, ağ yok, kaynak haritası yalnızca geliştirmede.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 5173, strictPort: true, host: "127.0.0.1" },
  build: {
    target: ["es2021", "chrome105", "safari15"],
    sourcemap: false,
    chunkSizeWarningLimit: 2000,
  },
  test: { environment: "node" },
});
