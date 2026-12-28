import { createFileRoute } from "@tanstack/react-router";
import { siteConfig } from "@/lib/seo";

const manifest = {
  name: siteConfig.name,
  short_name: siteConfig.shortName,
  description: siteConfig.description,
  start_url: "/docs",
  display: "standalone",
  background_color: "#000000",
  theme_color: "#000000",
  lang: "en",
  icons: [
    { src: "/favicon.ico", sizes: "16x16 32x32 48x48", type: "image/x-icon" },
    { src: "/icon-192.png", sizes: "192x192", type: "image/png" },
    { src: "/icon-512.png", sizes: "512x512", type: "image/png" },
  ],
};

export const Route = createFileRoute("/manifest.webmanifest")({
  server: {
    handlers: {
      GET: () =>
        Response.json(manifest, { headers: { "content-type": "application/manifest+json" } }),
    },
  },
});
