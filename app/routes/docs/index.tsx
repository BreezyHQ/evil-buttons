import { createFileRoute } from "@tanstack/react-router";
import { DocsPage } from "@/components/docs-page";
import { createPageHead } from "@/lib/seo";

export const Route = createFileRoute("/docs/")({
  loader: async () => (await import("@/lib/docs-route")).loadDocsPage(),
  head: ({ loaderData }) =>
    loaderData ? createPageHead({ ...loaderData, type: "article" }) : {},
  component: () => <DocsPage />,
});
