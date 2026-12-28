import { createFileRoute } from "@tanstack/react-router";
import { docPages } from "@/lib/docs";
import { absoluteUrl } from "@/lib/seo";

type Entry = { path: string; changefreq: "daily" | "weekly"; priority: number };

const entries: Entry[] = [
  { path: "/", changefreq: "weekly", priority: 1 },
  { path: "/stats", changefreq: "daily", priority: 0.5 },
  { path: "/docs", changefreq: "weekly", priority: 1 },
  ...docPages.map((page): Entry => ({ path: page.url, changefreq: "weekly", priority: 0.8 })),
];

function sitemap() {
  const lastmod = new Date().toISOString();
  const urls = entries.map(
    ({ path, changefreq, priority }) =>
      `<url>\n<loc>${absoluteUrl(path)}</loc>\n<lastmod>${lastmod}</lastmod>\n<changefreq>${changefreq}</changefreq>\n<priority>${priority}</priority>\n</url>`,
  );
  return `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls.join("\n")}\n</urlset>\n`;
}

export const Route = createFileRoute("/sitemap.xml")({
  server: {
    handlers: {
      GET: () => new Response(sitemap(), { headers: { "content-type": "application/xml" } }),
    },
  },
});
