import { defineConfig } from "vite";

export default defineConfig({
  root: "web",
  base: "/idea-orchard/",
  build: {
    outDir: "../dist",
    emptyOutDir: true,
    sourcemap: true,
  },
});
