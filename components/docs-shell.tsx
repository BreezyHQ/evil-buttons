import Link from "next/link";
import Image from "next/image";
import type { ReactNode } from "react";
import { DocsCommandMenu } from "@/components/docs-command-menu";
import { DocsSidebar, type DocsNavSection } from "@/components/docs-sidebar";
import type { Framework } from "@/lib/framework";

type DocsNavPage = {
  title: string;
  url: string;
  framework: Framework;
};

type DocsShellProps = {
  children: ReactNode;
  componentPages: DocsNavPage[];
  sections: Record<Framework, DocsNavSection[]>;
  counterparts: Record<string, string>;
};

export function DocsShell({
  children,
  componentPages,
  sections,
  counterparts,
}: DocsShellProps) {
  return (
    <div
      data-docs-scroll
      className="docs-scroll relative h-dvh overflow-y-auto bg-background font-display text-foreground md:bg-chrome"
    >
      <div className="mx-auto flex w-full max-w-[1440px] md:gap-4 md:px-3 lg:gap-6">
        <DocsSidebar
          sections={sections}
          counterparts={counterparts}
          brand={
            <Link
              href="/"
              className="flex items-center gap-2 rounded-md text-sidebar-foreground transition-opacity hover:opacity-80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring"
            >
              <Image
                src="/logo.png"
                alt=""
                width={512}
                height={512}
                className="h-auto w-7"
              />
              <span className="text-[15px] font-semibold tracking-tight">
                EvilButtons
              </span>
            </Link>
          }
        />
        <main className="min-w-0 flex-1">{children}</main>
      </div>
      <DocsCommandMenu pages={componentPages} />
    </div>
  );
}
