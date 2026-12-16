import { GithubLogoIcon } from "@phosphor-icons/react/dist/ssr";
import Image from "next/image";
import Link from "next/link";
import { DocsCommandMenu } from "@/components/docs-command-menu";
import { DocsMobileNav, type DocsNavSection } from "@/components/docs-sidebar";
import { FrameworkSwitch } from "@/components/framework-switch";
import { ThemeToggle } from "@/components/theme-toggle";
import type { Framework } from "@/lib/framework";
import { siteConfig } from "@/lib/seo";

type DocsTopBarProps = {
  sections: Record<Framework, DocsNavSection[]>;
  counterparts: Record<string, string>;
  pages: { title: string; url: string; framework: Framework }[];
};

/** Full-width bar over the docs: brand, framework, search and site links. */
export function DocsTopBar({ sections, counterparts, pages }: DocsTopBarProps) {
  return (
    <header className="sticky top-0 z-40 border-b border-border bg-background/85 backdrop-blur-md">
      <div className="mx-auto flex h-14 max-w-[1440px] items-center gap-3 px-3 md:px-4">
        <DocsMobileNav sections={sections} counterparts={counterparts} />
        <Link
          href="/"
          className="flex items-center gap-2 text-foreground transition-opacity hover:opacity-80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring md:w-56"
        >
          <Image src="/logo.png" alt="" width={512} height={512} className="h-auto w-7" />
          <span className="text-[15px] font-semibold tracking-tight">EvilButtons</span>
          <span className="hidden font-mono text-[10.5px] tracking-[0.18em] text-muted-foreground uppercase sm:inline">
            / Docs
          </span>
        </Link>
        <FrameworkSwitch counterparts={counterparts} className="hidden md:grid" />
        <div className="ml-auto flex items-center gap-2">
          <DocsCommandMenu pages={pages} />
          <a
            href={siteConfig.github}
            target="_blank"
            rel="noreferrer"
            aria-label="GitHub"
            className="inline-flex size-8 items-center justify-center text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          >
            <GithubLogoIcon size={16} />
          </a>
          <ThemeToggle />
        </div>
      </div>
    </header>
  );
}
