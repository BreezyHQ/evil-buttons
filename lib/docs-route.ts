import { notFound } from "@tanstack/react-router";
import { preloadPreview } from "@/components/landing/previews";
import { findDocPage, loadDoc } from "@/lib/docs";
import { frameworkOf } from "@/lib/framework";

/**
 * Loads a docs page's chunk and button before the page renders; its live props
 * panel loads itself afterwards. Returns what the route's `head` needs, so the
 * docs index stays out of the site's entry chunk.
 */
export async function loadDocsPage(slug?: string) {
  const page = findDocPage(slug);
  if (!page) throw notFound();
  const { registryName } = await loadDoc(page.slug);
  // Without it the preview card stays empty; the rest of the page is worth showing.
  if (registryName) await preloadPreview(registryName).catch(() => undefined);
  return {
    title: frameworkOf(page.url) === "GPUI" ? `${page.title} for GPUI` : page.title,
    description: page.description,
    path: page.url,
  };
}
