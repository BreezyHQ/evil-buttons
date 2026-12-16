import type { ReactNode } from "react";
import { type DocsNavSection, DocsSidebar } from "@/components/docs-sidebar";
import { DocsTopBar } from "@/components/docs-top-bar";
import type { Framework } from "@/lib/framework";

type DocsShellProps = {
  children: ReactNode;
  componentPages: { title: string; url: string; framework: Framework }[];
  sections: Record<Framework, DocsNavSection[]>;
  counterparts: Record<string, string>;
};

/**
 * Docs chrome: a full-width top bar, then sidebar | page, ruled apart with
 * hairlines instead of floating cards. `.docs-theme` gives the docs the
 * landing shader's blue as their accent.
 */
export function DocsShell({ children, componentPages, sections, counterparts }: DocsShellProps) {
  return (
    <div
      data-docs-scroll
      className="docs-theme docs-scroll relative h-dvh overflow-y-auto bg-background font-display text-foreground"
    >
      <DocsTopBar sections={sections} counterparts={counterparts} pages={componentPages} />
      <div className="mx-auto flex w-full max-w-[1440px]">
        <DocsSidebar sections={sections} />
        <main className="min-w-0 flex-1">{children}</main>
      </div>
    </div>
  );
}
