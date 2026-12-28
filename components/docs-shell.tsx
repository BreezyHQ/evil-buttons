import type { ReactNode } from "react";
import { DocsCommandMenu } from "@/components/docs-command-menu";
import { DocsMobileNav, DocsSidebar } from "@/components/docs-sidebar";
import { docsNavPages, docsSections } from "@/lib/docs-nav";

/**
 * Docs chrome: sidebar | page | contents, ruled apart with hairlines; no top
 * bar. `.docs-theme` gives the docs the landing shader's blue as their accent.
 */
export function DocsShell({ children }: { children: ReactNode }) {
  return (
    <div
      data-docs-scroll
      data-scroll-restoration-id="docs"
      className="docs-theme docs-scroll relative h-dvh overflow-y-auto bg-background font-display text-foreground"
    >
      <DocsMobileNav sections={docsSections} />
      <div className="mx-auto flex w-full max-w-[1440px]">
        <DocsSidebar sections={docsSections} />
        <main className="min-w-0 flex-1">{children}</main>
      </div>
      <DocsCommandMenu pages={docsNavPages} />
    </div>
  );
}
