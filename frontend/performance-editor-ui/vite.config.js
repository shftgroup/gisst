import { resolve } from "path";
import { defineConfig } from "vite";
import dts from "vite-plugin-dts";
import mockApiPlugin from "@gisst/vite-mock-api";

export default defineConfig({
  server: {
    host: true,
    port: 5174,
    open: false,
  },
  build: {
    lib: {
      entry: resolve(import.meta.dirname, "src/ts/main.ts"),
      name: "performance-editor-ui",
      formats: ["es"],
      fileName: "performance-editor-ui",
    },
    sourcemap: true,
    outDir: "dist",
  },
  plugins: [
    dts({
      insertTypesEntry: true,
      copyDtsFiles: true,
    }),
    mockApiPlugin(),
  ],
});
