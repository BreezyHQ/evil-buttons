import type { DocsNavSection } from "@/components/docs-sidebar";
import { docPages } from "@/lib/docs";
import { DOCS_CATEGORIES } from "@/lib/docs-categories";
import { counterpartUrl, DOCS_ROOT, frameworkOf, type Framework } from "@/lib/framework";

const UNCATEGORIZED = "Other";

export type DocsNavPage = {
  title: string;
  url: string;
  category: string;
  framework: Framework;
};

/** Every docs page, A–Z, tagged with its framework and category. */
export const docsNavPages: DocsNavPage[] = docPages
  .map((page) => ({
    title: page.title,
    url: page.url,
    category: page.category ?? UNCATEGORIZED,
    framework: frameworkOf(page.url),
  }))
  .sort((a, b) => a.title.localeCompare(b.title, "en"));

/** One framework's sidebar: its pages grouped by category, in category order. */
function getSections(framework: Framework): DocsNavSection[] {
  return [...DOCS_CATEGORIES, UNCATEGORIZED]
    .map((category) => ({
      title: category,
      pages: docsNavPages.filter(
        (page) => page.framework === framework && page.category === category,
      ),
    }))
    .filter((section) => section.pages.length > 0);
}

export const docsSections: Record<Framework, DocsNavSection[]> = {
  React: getSections("React"),
  GPUI: getSections("GPUI"),
};

const urls = new Set(docsNavPages.map((page) => page.url));

/** Where the React | GPUI switch goes from a docs url. */
export function getCounterpart(url: string): string {
  return counterpartUrl(url, (candidate) => urls.has(candidate));
}

/** The same button in the other framework, or null when it hasn't been ported. */
export function getPortedPage(url: string): string | null {
  const counterpart = getCounterpart(url);
  return Object.values(DOCS_ROOT).includes(counterpart) ? null : counterpart;
}

/** The pages before and after `url`, in sidebar order. */
export function getPager(url: string) {
  const order = docsSections[frameworkOf(url)].flatMap((section) => section.pages);
  const index = order.findIndex((page) => page.url === url);
  return {
    prev: index > 0 ? order[index - 1] : null,
    next: index >= 0 && index < order.length - 1 ? order[index + 1] : null,
  };
}
