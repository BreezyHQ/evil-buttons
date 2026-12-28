import { createRouter } from "@tanstack/react-router";
import { ErrorPage } from "@/components/error-page";
import { NotFound } from "@/components/not-found";
import { preloadCurrentPage } from "@/lib/preload-page";
import { routeTree } from "./routeTree.gen";

export function getRouter() {
  return createRouter({
    routeTree,
    hydrate: preloadCurrentPage,
    // Pages load when a link is hovered or focused, not when it's on screen.
    defaultPreload: "intent",
    // Loaders only import chunks and read hourly stats; nothing goes stale mid-visit.
    defaultStaleTime: Infinity,
    defaultPreloadStaleTime: Infinity,
    scrollRestoration: true,
    scrollToTopSelectors: ["[data-docs-scroll]"],
    defaultErrorComponent: ErrorPage,
    defaultNotFoundComponent: NotFound,
  });
}

declare module "@tanstack/react-router" {
  interface Register {
    router: ReturnType<typeof getRouter>;
  }
}
