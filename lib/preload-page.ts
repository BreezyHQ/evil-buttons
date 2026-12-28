import { isNotFound } from "@tanstack/react-router";
import { reloadForNewDeploy } from "@/lib/new-deploy";

function currentPath() {
  const path = window.location.pathname.replace(/(.)\/$/, "$1");
  try {
    return decodeURIComponent(path);
  } catch {
    return path;
  }
}

/**
 * Loads the chunks the current page was rendered from. Route loaders do this
 * on navigation, but the first page arrives as HTML and its loaders don't run
 * again in the browser, so the router awaits this before hydrating.
 */
export async function preloadCurrentPage() {
  const path = currentPath();
  try {
    if (path === "/") {
      const { preloadShowcase } = await import("@/components/landing/showcase-preload");
      await preloadShowcase();
    } else if (path === "/docs" || path.startsWith("/docs/")) {
      const { loadDocsPage } = await import("@/lib/docs-route");
      await loadDocsPage(path.slice("/docs/".length));
    }
  } catch (error) {
    // An unknown page has nothing to load; it renders the 404.
    if (isNotFound(error)) return;
    console.error(error);
    reloadForNewDeploy(error);
    // Hydrating without its chunk would replace the page with an error. Left as
    // the HTML it arrived as, it can still be read and its links work.
    await new Promise(() => {});
  }
}
