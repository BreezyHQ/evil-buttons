import { createFileRoute } from "@tanstack/react-router";
import { LandingPage } from "@/components/landing/landing-page";
import { SponsorsSection } from "@/components/landing/sponsors-section";
import { TestimonialsSection } from "@/components/landing/testimonials-section";
import { loadStats } from "@/lib/load-stats";
import { createPageHead } from "@/lib/seo";

export const Route = createFileRoute("/")({
  loader: async () => {
    const { preloadShowcase } = await import("@/components/landing/showcase-preload");
    const [{ stars, pageViews }] = await Promise.all([loadStats(), preloadShowcase()]);
    return { stars, pageViews };
  },
  head: () => createPageHead({ path: "/" }),
  component: HomePage,
});

function HomePage() {
  const { stars, pageViews } = Route.useLoaderData();

  return (
    <LandingPage stars={stars}>
      <TestimonialsSection />
      <SponsorsSection pageViews={pageViews} />
    </LandingPage>
  );
}
