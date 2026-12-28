import type { ComponentType } from "react";
import type { MDXComponents } from "mdx/types";
import type { DocsCategory } from "@/lib/docs-categories";
import type { RustApi } from "@/lib/agent-prompt";
import { DEFAULT_DOCS_SLUG } from "@/lib/docs-categories";
import { GPUI_SEGMENT } from "@/lib/framework";

type Frontmatter = { title: string; description?: string; category?: DocsCategory };

/** A compiled page: its body, plus what lib/mdx-plugins.ts reads from the source. */
type DocModule = {
  default: ComponentType<{ components?: MDXComponents }>;
  registryName: string | null;
  usageImport: string | null;
  rustApi: RustApi | null;
};

export type DocPage = Frontmatter & {
  /** Path under content/docs without the extension, e.g. `gpui/hold-button`. */
  slug: string;
  url: string;
};

const ROOT = "../content/docs/";

// Titles, descriptions and categories of every page, for the sidebar, search
// and pager. Small, and always needed, so it's bundled.
const frontmatter = import.meta.glob<Frontmatter>("../content/docs/**/*.mdx", {
  eager: true,
  import: "frontmatter",
  query: { collection: "docs", only: "frontmatter" },
});

// The pages themselves, one chunk each, loaded when opened.
const bodies = import.meta.glob<DocModule>("../content/docs/**/*.mdx", {
  query: { collection: "docs" },
});

export const docPages: DocPage[] = Object.entries(frontmatter).map(([file, data]) => {
  const slug = file.slice(ROOT.length, -".mdx".length);
  return { ...data, slug, url: `/docs/${slug}` };
});

const bySlug = new Map(docPages.map((page) => [page.slug, page]));

/** `/docs` and `/docs/gpui` have no page of their own; each shows its default button. */
export function findDocPage(slug = ""): DocPage | undefined {
  if (slug === "") return bySlug.get(DEFAULT_DOCS_SLUG);
  if (slug === GPUI_SEGMENT) return bySlug.get(`${GPUI_SEGMENT}/${DEFAULT_DOCS_SLUG}`);
  return bySlug.get(slug);
}

const loaded = new Map<string, DocModule>();

/** Loads a page's chunk. Route loaders await it, so the page renders in one go. */
export async function loadDoc(slug: string): Promise<DocModule> {
  const cached = loaded.get(slug);
  if (cached) return cached;
  const doc = await bodies[`${ROOT}${slug}.mdx`]();
  loaded.set(slug, doc);
  return doc;
}

export function getLoadedDoc(slug: string): DocModule {
  const doc = loaded.get(slug);
  if (!doc) throw new Error(`Docs page rendered before its loader ran: ${slug}`);
  return doc;
}
