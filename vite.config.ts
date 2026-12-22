import babel from "@rolldown/plugin-babel";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

const host = process.env["TAURI_DEV_HOST"];

export default defineConfig({
  plugins: [
    react(),
    tailwindcss(),
    babel({
      presets: [
        {
          preset: () => ({
            plugins: [
              ["@babel/plugin-proposal-decorators", { version: "2023-11" }],
            ],
          }),
          rolldown: {
            filter: {
              code: "@",
            },
          },
        },
      ],
    }),
  ],
  publicDir: "./src/public",
  resolve: {
    dedupe: ["react", "react-dom"],
    tsconfigPaths: true,
  },
  clearScreen: false,
  server: {
    port: 1444,
    strictPort: true,
    host: host || false,
    ...(host ? { hmr: { protocol: "ws", host, port: 1445 } } : {}),
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
});
