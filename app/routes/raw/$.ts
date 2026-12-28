import { createFileRoute } from "@tanstack/react-router";
import { findDocPage } from "@/lib/docs";
import { getPageMarkdown } from "@/lib/markdown";

export const Route = createFileRoute("/raw/$")({
  server: {
    handlers: {
      GET: async ({ params }) => {
        const page = params._splat ? findDocPage(params._splat) : undefined;
        if (!page) return new Response("Not found", { status: 404 });
        return new Response(await getPageMarkdown(page), {
          headers: { "content-type": "text/markdown; charset=utf-8" },
        });
      },
    },
  },
});
