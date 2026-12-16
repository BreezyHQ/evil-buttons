"use client";

import { HeartIcon, ListIcon, XLogoIcon } from "@phosphor-icons/react";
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
import { FrameworkSwitch } from "@/components/framework-switch";
import { DEFAULT_DOCS_SLUG } from "@/lib/docs-categories";
import { DOCS_ROOT, frameworkOf, type Framework } from "@/lib/framework";
import { cn } from "@/lib/utils";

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

      const start = performance.now();
      const step = (now: number) => {
        const t = Math.min((now - start) / RAIL_GLIDE_MS, 1);
        const e = 1 - Math.pow(1 - t, 4);
        draw(from.top + (top - from.top) * e, from.height + (height - from.height) * e);
        if (t < 1) frame = requestAnimationFrame(step);
      };
      frame = requestAnimationFrame(step);
    };

    place(true);

    const observer = new ResizeObserver(() => place(false));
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
  "inline-flex h-8 items-center gap-1.5 px-2 text-[12px] font-medium text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

function SidebarFooter() {
  return (
    <div className="flex items-center gap-1 border-t border-border px-3 py-2">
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
        className={cn(footerLink, "ml-auto hover:text-brand")}
      >
        <HeartIcon size={12} weight="fill" />
        Sponsor
      </a>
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
  "docs-scroll min-h-0 flex-1 overflow-y-auto px-2 pt-6 pb-4 [mask-image:linear-gradient(to_bottom,transparent,black_16px,black_calc(100%-16px),transparent)]";

/** The desktop sidebar: sticky under the top bar, ruled off from the page. */
export function DocsSidebar({
  sections,
}: {
  /** One sidebar per framework; the current path picks which one shows. */
  sections: Record<Framework, DocsNavSection[]>;
}) {
  const nav = useNav(sections);

  return (
    <aside className="sticky top-14 hidden h-[calc(100dvh-3.5rem)] w-64 shrink-0 flex-col self-start border-r border-border md:flex">
      <div className={navScroll}>{nav}</div>
      <SidebarFooter />
    </aside>
  );
}

/** Phones: the same nav in a sheet, opened from the top bar. */
export function DocsMobileNav({
  sections,
  counterparts,
}: {
  sections: Record<Framework, DocsNavSection[]>;
  counterparts: Record<string, string>;
}) {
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
          variant="ghost"
          size="icon"
          className="size-8 rounded-none text-foreground/70 md:hidden"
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
        <div className="flex h-14 shrink-0 items-center border-b border-border px-4">
          <FrameworkSwitch counterparts={counterparts} />
        </div>
        <div className={navScroll}>{nav}</div>
        <SidebarFooter />
      </SheetContent>
    </Sheet>
  );
}
