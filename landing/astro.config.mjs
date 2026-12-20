// @ts-check
import { defineConfig } from "astro/config";

export default defineConfig({
  // Used for absolute URLs (social preview image). Set SITE_URL in CI to your real domain.
  site: process.env.SITE_URL || "https://hydrodrag.luisvarela.dev",
  server: { host: "127.0.0.1", port: 4321 },
  devToolbar: { enabled: false },
});
