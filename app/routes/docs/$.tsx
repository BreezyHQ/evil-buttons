import { createFileRoute } from "@tanstack/react-router";
import { DocsPage } from "@/components/docs-page";
import { createPageHead } from "@/lib/seo";

/** `/docs/<button>`, `/docs/gpui` and `/docs/gpui/<button>`. */
export const Route = createFileRoute("/docs/$")({
  loader: async ({ params }) => (await import("@/lib/docs-route")).loadDocsPage(params._splat),
  head: ({ loaderData }) =>
    loaderData ? createPageHead({ ...loaderData, type: "article" }) : {},
  component: DocsSplat,
});

function DocsSplat() {
  const { _splat } = Route.useParams();
  return <DocsPage key={_splat} slug={_splat} />;
}
