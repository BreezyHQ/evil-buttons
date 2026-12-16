import type { ReactNode } from "react";
import { DocsShell } from "@/components/docs-shell";
import type { DocsNavSection } from "@/components/docs-sidebar";
import { DOCS_CATEGORIES } from "@/lib/docs-categories";
import {
  counterpartUrl,
  DOCS_ROOT,
  frameworkOf,
  type Framework,
} from "@/lib/framework";
import { source } from "@/lib/source";

const UNCATEGORIZED = "Other";

export default function DocsLayout({ children }: { children: ReactNode }) {
  const pages = source
    .getPages()
    .map((page) => ({
      title: page.data.title ?? page.slugs.at(-1) ?? "Untitled",
      url: page.url,
      category: page.data.category ?? UNCATEGORIZED,
      framework: frameworkOf(page.url),
    }))
    .sort((a, b) => a.title.localeCompare(b.title));

  // Each framework gets its own sidebar, grouped by the same categories.
  const sectionsFor = (framework: Framework): DocsNavSection[] =>
    [...DOCS_CATEGORIES, UNCATEGORIZED]
      .map((category) => ({
        title: category,
        pages: pages.filter(
          (page) => page.framework === framework && page.category === category,
        ),
      }))
      .filter((section) => section.pages.length > 0);
  const sections = { React: sectionsFor("React"), GPUI: sectionsFor("GPUI") };

  // Where the React | GPUI switch goes from each page.
  const urls = new Set(pages.map((page) => page.url));
  const exists = (url: string) => urls.has(url);
  const counterparts = Object.fromEntries(
    [...urls, ...Object.values(DOCS_ROOT)].map((url) => [
      url,
      counterpartUrl(url, exists),
    ]),
  );

  return (
    <DocsShell
      componentPages={pages}
      sections={sections}
      counterparts={counterparts}
    >
      {children}
    </DocsShell>
  );
}
