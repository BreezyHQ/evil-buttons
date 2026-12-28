import { createFileRoute } from "@tanstack/react-router";
import { LandingFooter } from "@/components/landing/landing-footer";
import { Navbar } from "@/components/landing/landing-page";
import { StatsSection } from "@/components/stats/stats-section";
import { loadStats } from "@/lib/load-stats";
import { createPageHead } from "@/lib/seo";

export const Route = createFileRoute("/stats")({
  loader: () => loadStats(),
  head: () =>
    createPageHead({
      title: "Stats",
      description:
        "GitHub stars, page views, top referrers and the most-copied Evil Buttons, live.",
      path: "/stats",
    }),
  component: StatsPage,
});

function StatsPage() {
  const stats = Route.useLoaderData();

  return (
    // <body> never scrolls, so the page is its own scroll container, as on the landing.
    <div className="docs-scroll h-full overflow-y-auto bg-background text-foreground">
      <Navbar />
      <StatsSection stats={stats} />
      <LandingFooter />
    </div>
  );
}
