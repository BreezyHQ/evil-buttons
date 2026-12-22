/**
 * Evil Buttons ships twice from one docs site: the React/shadcn registry under
 * /docs and the Rust/GPUI crate under /docs/gpui. Both use the same slugs, so a
 * page on one side links straight to the same button on the other.
 */
export const FRAMEWORKS = ["React", "GPUI"] as const;
export type Framework = (typeof FRAMEWORKS)[number];

/** Where each framework's docs live. */
export const DOCS_ROOT: Record<Framework, string> = {
  React: "/docs",
  GPUI: "/docs/gpui",
};

/** First slug segment of the GPUI docs (content/docs/gpui/). */
export const GPUI_SEGMENT = "gpui";

export function frameworkOf(pathname: string): Framework {
  return pathname === DOCS_ROOT.GPUI || pathname.startsWith(`${DOCS_ROOT.GPUI}/`)
    ? "GPUI"
    : "React";
}

/** The button's slug within its framework (`/docs/gpui/hold-button` → `hold-button`). */
export function buttonSlug(pathname: string): string | null {
  const root = DOCS_ROOT[frameworkOf(pathname)];
  const rest = pathname.slice(root.length).replace(/^\/|\/$/g, "");
  return rest && !rest.includes("/") ? rest : null;
}

/**
 * The same button's page in the other framework, or that framework's docs
 * index when it hasn't been ported. `exists` says which urls have a page.
 */
export function counterpartUrl(pathname: string, exists: (url: string) => boolean): string {
  const other: Framework = frameworkOf(pathname) === "React" ? "GPUI" : "React";
  const slug = buttonSlug(pathname);
  const url = slug ? `${DOCS_ROOT[other]}/${slug}` : DOCS_ROOT[other];
  return exists(url) ? url : DOCS_ROOT[other];
}
