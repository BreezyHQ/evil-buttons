import { createFileRoute } from "@tanstack/react-router";
import { absoluteUrl, getSiteUrl } from "@/lib/seo";

const robots = `User-Agent: *
Allow: /
Disallow: /api/

Host: ${getSiteUrl()}
Sitemap: ${absoluteUrl("/sitemap.xml")}
`;

export const Route = createFileRoute("/robots.txt")({
  server: {
    handlers: {
      GET: () => new Response(robots, { headers: { "content-type": "text/plain" } }),
    },
  },
});
