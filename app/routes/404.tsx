import { createFileRoute } from "@tanstack/react-router";
import { NotFound } from "@/components/not-found";
import { siteConfig } from "@/lib/seo";

/** Prerendered to 404.html, which Vercel serves for every unknown url. */
export const Route = createFileRoute("/404")({
  head: () => ({
    meta: [
      { title: `Page not found | ${siteConfig.name}` },
      { name: "robots", content: "noindex" },
    ],
  }),
  component: NotFound,
});
