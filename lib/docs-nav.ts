import type { DocsNavSection } from "@/components/docs-sidebar";
import { DOCS_CATEGORIES } from "@/lib/docs-categories";
import { counterpartUrl, DOCS_ROOT, frameworkOf, type Framework } from "@/lib/framework";
import { source } from "@/lib/source";

const UNCATEGORIZED = "Other";

export type DocsNavPage = {
  title: string;
  url: string;
  category: string;
  framework: Framework;
};

/** Every docs page, A–Z, tagged with its framework and category. */
export function getDocsPages(): DocsNavPage[] {
  return source
    .getPages()
    .map((page) => ({
      title: page.data.title ?? page.slugs.at(-1) ?? "Untitled",
      url: page.url,
      category: page.data.category ?? UNCATEGORIZED,
      framework: frameworkOf(page.url),
    }))
    .sort((a, b) => a.title.localeCompare(b.title));
}

/** One framework's sidebar: its pages grouped by category, in category order. */
export function getDocsSections(framework: Framework, pages = getDocsPages()): DocsNavSection[] {
  return [...DOCS_CATEGORIES, UNCATEGORIZED]
    .map((category) => ({
      title: category,
      pages: pages.filter((page) => page.framework === framework && page.category === category),
    }))
    .filter((section) => section.pages.length > 0);
}

/** Where the React | GPUI switch goes from each docs url. */
export function getCounterparts(pages = getDocsPages()): Record<string, string> {
  const urls = new Set(pages.map((page) => page.url));
  return Object.fromEntries(
    [...urls, ...Object.values(DOCS_ROOT)].map((url) => [
      url,
      counterpartUrl(url, (candidate) => urls.has(candidate)),
    ]),
  );
}

/** The pages before and after `url`, in sidebar order. */
export function getPager(url: string) {
  const order = getDocsSections(frameworkOf(url)).flatMap((section) => section.pages);
  const index = order.findIndex((page) => page.url === url);
  return {
    prev: index > 0 ? order[index - 1] : null,
    next: index >= 0 && index < order.length - 1 ? order[index + 1] : null,
  };
}
