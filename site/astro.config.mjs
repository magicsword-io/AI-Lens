import { defineConfig } from "astro/config";
import sitemap from "@astrojs/sitemap";
import { basePath, siteURL } from "./scripts/site.mjs";

export default defineConfig({
  site: siteURL(),
  base: basePath(),
  output: "static",
  trailingSlash: "always",
  integrations: [sitemap()],
});
