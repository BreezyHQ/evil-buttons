import type { ReactNode } from "react";
import { DocsCommandMenu } from "@/components/docs-command-menu";
import { type DocsNavSection, DocsMobileNav, DocsSidebar } from "@/components/docs-sidebar";
import type { Framework } from "@/lib/framework";

type DocsShellProps = {
  children: ReactNode;
  componentPages: { title: string; url: string; framework: Framework }[];
  sections: Record<Framework, DocsNavSection[]>;
  counterparts: Record<string, string>;
};

/**
 * Docs chrome: sidebar | page | contents, ruled apart with hairlines; no top
 * bar. `.docs-theme` gives the docs the landing shader's blue as their accent.
 */
export function DocsShell({ children, componentPages, sections, counterparts }: DocsShellProps) {
  return (
    <div
      data-docs-scroll
      className="docs-theme docs-scroll relative h-dvh overflow-y-auto bg-background font-display text-foreground"
    >
      <DocsMobileNav sections={sections} counterparts={counterparts} />
      <div className="mx-auto flex w-full max-w-[1440px]">
        <DocsSidebar sections={sections} counterparts={counterparts} />
        <main className="min-w-0 flex-1">{children}</main>
      </div>
      <DocsCommandMenu pages={componentPages} />
    </div>
  );
}
