"use client";

import { GithubLogoIcon, HeartIcon, ListIcon, XLogoIcon } from "@phosphor-icons/react";
import Image from "next/image";
import Link from "next/link";
import { usePathname } from "next/navigation";
import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { Button } from "@/components/ui/button";
import {
  Sheet,
  SheetContent,
  SheetTitle,
  SheetTrigger,
} from "@/components/ui/sheet";
import { DocsSearchButton } from "@/components/docs-command-menu";
import { FrameworkSwitch } from "@/components/framework-switch";
import { ThemeToggle } from "@/components/theme-toggle";
import { DEFAULT_DOCS_SLUG } from "@/lib/docs-categories";
import { DOCS_ROOT, frameworkOf, type Framework } from "@/lib/framework";
import { siteConfig } from "@/lib/seo";
import { cn } from "@/lib/utils";
// Imported so its URL changes with the file; a cached old logo can't linger.
import logo from "@/public/logo.png";

type DocsNavPage = {
  title: string;
  url: string;
};

export type DocsNavSection = {
  title: string;
  pages: DocsNavPage[];
};

// The rail's corner radius, width (to just short of the link text) and glide.
const RAIL_RADIUS = 9;
const RAIL_WIDTH = 11;
const RAIL_GLIDE_MS = 450;

function DocsNav({
  sections,
  defaultPageUrl,
}: {
  sections: DocsNavSection[];
  defaultPageUrl?: string;
}) {
  const pathname = usePathname();
  const navRef = useRef<HTMLElement>(null);
  const railRef = useRef<SVGSVGElement>(null);
  const pathRef = useRef<SVGPathElement>(null);
  const shown = useRef<{ top: number; height: number } | null>(null);

  const activeUrl =
    pathname === DOCS_ROOT[frameworkOf(pathname)]
      ? (defaultPageUrl ?? pathname)
      : pathname;

  // One dotted path runs down the active section from its first link and
  // curls into the current page. First placement and re-measures are
  // instant; route changes glide, redrawing the path each frame so the dots
  // stay evenly spaced the whole way.
  useLayoutEffect(() => {
    const nav = navRef.current;
    const rail = railRef.current;
    const path = pathRef.current;
    if (!nav || !rail || !path) return;
    let frame = 0;

    const draw = (top: number, height: number) => {
      const r = Math.min(RAIL_RADIUS, height);
      rail.style.transform = `translateY(${top}px)`;
      rail.setAttribute("height", `${height + 2}`);
      path.setAttribute(
        "d",
        `M1 1 V${height + 1 - r} Q1 ${height + 1} ${1 + r} ${height + 1} H${RAIL_WIDTH - 1}`,
      );
      shown.current = { top, height };
    };

    const place = (animate: boolean) => {
      cancelAnimationFrame(frame);
      const link = nav.querySelector<HTMLElement>('[aria-current="page"]');
      const list = link?.closest("ul");
      if (!link || !list) {
        rail.style.opacity = "0";
        shown.current = null;
        return;
      }

      const top = list.offsetTop + 4;
      const height = Math.max(link.offsetTop + link.offsetHeight / 2 - top, 4);
      const from = shown.current;
      rail.style.opacity = "1";
      const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
      if (!animate || !from || reduce) {
        draw(top, height);
        return;
      }

      // The clock starts on the first frame, after the new page has painted.
      let start = -1;
      const step = (now: number) => {
        if (start < 0) start = now;
        const t = Math.min((now - start) / RAIL_GLIDE_MS, 1);
        const e = 1 - Math.pow(1 - t, 4);
        draw(from.top + (top - from.top) * e, from.height + (height - from.height) * e);
        if (t < 1) frame = requestAnimationFrame(step);
      };
      frame = requestAnimationFrame(step);
    };

    place(true);

    // ResizeObserver reports once as soon as it starts observing; skip that
    // one, or it would snap the rail and cancel the glide just started.
    let initial = true;
    const observer = new ResizeObserver(() => {
      if (initial) {
        initial = false;
        return;
      }
      place(false);
    });
    observer.observe(nav);
    return () => {
      observer.disconnect();
      cancelAnimationFrame(frame);
    };
  }, [activeUrl]);

  return (
    <nav ref={navRef} aria-label="Docs" className="relative flex flex-col gap-6">
      <svg
        ref={railRef}
        aria-hidden
        width={RAIL_WIDTH}
        height="0"
        fill="none"
        className="pointer-events-none absolute top-0 left-[14px] overflow-visible text-brand opacity-0"
      >
        <path
          ref={pathRef}
          stroke="currentColor"
          strokeWidth="1.5"
          strokeLinecap="round"
          strokeLinejoin="round"
          strokeDasharray="0 3.5"
        />
      </svg>
      {sections.map((section) => (
        <div key={section.title} className="flex flex-col gap-1.5">
          <p className="px-3 font-mono text-[10.5px] font-medium tracking-[0.18em] text-muted-foreground/70 uppercase">
            {section.title}
          </p>
          <ul className="flex flex-col">
            {section.pages.map((page) => {
              const active = page.url === activeUrl;

              return (
                <li key={page.url}>
                  <Link
                    href={page.url}
                    aria-current={active ? "page" : undefined}
                    className={cn(
                      "block truncate rounded-md py-1.5 pr-3 text-sm transition-[padding,color] duration-300 ease-[cubic-bezier(0.22,1,0.36,1)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring motion-reduce:transition-none",
                      active
                        ? "pl-7 font-medium text-brand"
                        : "pl-7 text-muted-foreground hover:pl-8 hover:text-foreground",
                    )}
                  >
                    {page.title}
                  </Link>
                </li>
              );
            })}
          </ul>
        </div>
      ))}
    </nav>
  );
}

const footerLink =
  "inline-flex size-8 items-center justify-center text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

/** Brand, framework and search: what used to live in a top bar. */
function SidebarHead({ counterparts }: { counterparts: Record<string, string> }) {
  return (
    <div className="flex shrink-0 flex-col gap-3 px-4 pt-4 pb-3">
      <Link
        href="/"
        className="flex h-8 items-center gap-2 text-foreground transition-opacity hover:opacity-80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
      >
        <Image src={logo} alt="" className="h-auto w-7" />
        <span className="text-[15px] font-semibold tracking-tight">EvilButtons</span>
      </Link>
      <FrameworkSwitch counterparts={counterparts} />
      <DocsSearchButton />
    </div>
  );
}

function SidebarFooter() {
  return (
    <div className="flex items-center gap-0.5 border-t border-border px-3 py-2">
      <a
        href={siteConfig.github}
        target="_blank"
        rel="noreferrer"
        className={footerLink}
        aria-label="GitHub"
      >
        <GithubLogoIcon size={15} />
      </a>
      <a
        href="https://x.com/radiumcoders"
        target="_blank"
        rel="noopener noreferrer"
        className={footerLink}
        aria-label="X (Twitter)"
      >
        <XLogoIcon size={14} />
      </a>
      <a
        href="https://github.com/sponsors/radiumcoders"
        target="_blank"
        rel="noopener noreferrer"
        className="ml-auto inline-flex h-8 items-center gap-1.5 px-2 text-[12px] font-medium text-muted-foreground transition-colors hover:text-brand focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
      >
        <HeartIcon size={12} weight="fill" />
        Sponsor
      </a>
      <ThemeToggle />
    </div>
  );
}

function useNav(sections: Record<Framework, DocsNavSection[]>) {
  const framework = frameworkOf(usePathname());
  return (
    <DocsNav
      sections={sections[framework]}
      defaultPageUrl={`${DOCS_ROOT[framework]}/${DEFAULT_DOCS_SLUG}`}
    />
  );
}

const navScroll =
  "docs-scroll min-h-0 flex-1 overflow-y-auto px-2 pt-4 pb-4 [mask-image:linear-gradient(to_bottom,transparent,black_16px,black_calc(100%-16px),transparent)]";

type SidebarProps = {
  /** One sidebar per framework; the current path picks which one shows. */
  sections: Record<Framework, DocsNavSection[]>;
  /** Where the React | GPUI switch goes from each docs url. */
  counterparts: Record<string, string>;
};

/** The desktop sidebar: full height, ruled off from the page. */
export function DocsSidebar({ sections, counterparts }: SidebarProps) {
  const nav = useNav(sections);

  return (
    <aside className="sticky top-0 hidden h-dvh w-64 shrink-0 flex-col self-start border-r border-border md:flex">
      <SidebarHead counterparts={counterparts} />
      <div className={navScroll}>{nav}</div>
      <SidebarFooter />
    </aside>
  );
}

/** Phones: the same sidebar in a sheet, from a floating menu button. */
export function DocsMobileNav({ sections, counterparts }: SidebarProps) {
  const pathname = usePathname();
  const [open, setOpen] = useState(false);
  const nav = useNav(sections);

  useEffect(() => {
    const rafId = window.requestAnimationFrame(() => setOpen(false));
    return () => window.cancelAnimationFrame(rafId);
  }, [pathname]);

  return (
    <Sheet open={open} onOpenChange={setOpen}>
      <SheetTrigger asChild>
        <Button
          type="button"
          variant="outline"
          size="icon"
          className="fixed top-3 left-3 z-50 size-9 rounded-none bg-background/90 text-foreground/70 backdrop-blur md:hidden"
          aria-label="Open menu"
        >
          <ListIcon size={16} />
        </Button>
      </SheetTrigger>
      <SheetContent
        side="left"
        className="flex w-72 flex-col gap-0 border-border bg-background p-0 text-foreground"
        showCloseButton
      >
        <SheetTitle className="sr-only">Docs</SheetTitle>
        <SidebarHead counterparts={counterparts} />
        <div className={navScroll}>{nav}</div>
        <SidebarFooter />
      </SheetContent>
    </Sheet>
  );
}
