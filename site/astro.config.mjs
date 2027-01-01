// @ts-check
import { defineConfig } from "astro/config";

export default defineConfig({
  site: "https://awesome.ratatui.rs",
  trailingSlash: "always",
  vite: {
    // The data lives one level up, in the repository's data/ folder.
    server: { fs: { allow: [".."] } },
  },
});
