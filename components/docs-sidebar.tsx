"use client";

import {
  GithubLogoIcon,
  HeartIcon,
  ListIcon,
  XLogoIcon,
} from "@phosphor-icons/react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type ReactNode,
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

type DocsSidebarProps = {
  /** One sidebar per framework; the current path picks which one shows. */
  sections: Record<Framework, DocsNavSection[]>;
  /** Where the React | GPUI switch goes from each docs url. */
  counterparts: Record<string, string>;
  brand: ReactNode;
};

function DocsNav({
  sections,
  defaultPageUrl,
}: {
  sections: DocsNavSection[];
  defaultPageUrl?: string;
}) {
  const pathname = usePathname();
  const navRef = useRef<HTMLElement>(null);
  const railRef = useRef<HTMLSpanElement>(null);
  const placed = useRef(false);

  const activeUrl =
    pathname === DOCS_ROOT[frameworkOf(pathname)]
      ? (defaultPageUrl ?? pathname)
      : pathname;

  // A dotted rail runs down the active section from its first link and curls
  // into the current page. The first placement (and any re-measure after
  // fonts or layout settle) is instant; route changes glide.
  useLayoutEffect(() => {
    const nav = navRef.current;
    const rail = railRef.current;
    if (!nav || !rail) return;

    const place = (animate: boolean) => {
      const link = nav.querySelector<HTMLElement>('[aria-current="page"]');
      const list = link?.closest("ul");
      if (!link || !list) {
        rail.style.opacity = "0";
        placed.current = false;
        return;
      }

      const top = list.offsetTop + 6;
      const bottom = link.offsetTop + link.offsetHeight / 2;
      rail.dataset.animate = animate && placed.current ? "true" : "false";
      rail.style.transform = `translateY(${top}px)`;
      rail.style.height = `${Math.max(bottom - top, 8)}px`;
      rail.style.opacity = "1";
      placed.current = true;
    };

    place(true);

    const observer = new ResizeObserver(() => place(false));
    observer.observe(nav);
    return () => observer.disconnect();
  }, [activeUrl]);

  return (
    <nav ref={navRef} aria-label="Docs" className="relative flex flex-col gap-6">
      <span
        ref={railRef}
        aria-hidden
        data-animate="false"
        className="pointer-events-none absolute top-0 left-[15px] w-3 text-brand opacity-0 data-[animate=true]:transition-[transform,height] data-[animate=true]:duration-500 data-[animate=true]:ease-[cubic-bezier(0.22,1,0.36,1)] motion-reduce:transition-none!"
      >
        <span className="absolute top-0 bottom-[6px] left-0 w-[2px] bg-[radial-gradient(circle,currentColor_0.75px,transparent_1.1px)] bg-size-[2px_4px] bg-repeat-y" />
        <svg
          viewBox="0 0 12 6"
          width="12"
          height="6"
          fill="none"
          className="absolute -bottom-[0.75px] left-0 overflow-visible"
        >
          <path
            d="M1 0 Q1 5.25 6 5.25 H11"
            stroke="currentColor"
            strokeWidth="1.5"
            strokeLinecap="round"
            strokeDasharray="0 4"
          />
        </svg>
      </span>
      {sections.map((section) => (
        <div key={section.title} className="flex flex-col gap-1.5">
          <p className="px-3 font-mono text-[11px] font-medium tracking-[0.14em] text-muted-foreground/70 uppercase">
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
                        ? "pl-7 font-medium text-foreground"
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

const iconLinkClass =
  "inline-flex size-8 items-center justify-center rounded-md text-sidebar-foreground/50 transition-colors hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring";

function DocsSidebarChrome({
  brand,
  counterparts,
  children,
}: {
  brand: ReactNode;
  counterparts: Record<string, string>;
  children: ReactNode;
}) {
  return (
    <div className="flex h-full min-h-0 flex-col">
      <div className="flex h-14 shrink-0 items-center px-4">{brand}</div>
      <FrameworkSwitch counterparts={counterparts} />
      <div className="docs-scroll min-h-0 flex-1 overflow-y-auto px-2 py-2 [mask-image:linear-gradient(to_bottom,transparent,black_12px,black_calc(100%-16px),transparent)]">
        {children}
      </div>
      <div className="flex items-center gap-0.5 border-t border-border p-2">
        <a
          href="https://github.com/radiumcoders/evil-buttons"
          target="_blank"
          rel="noopener noreferrer"
          className={iconLinkClass}
          aria-label="GitHub"
        >
          <GithubLogoIcon size={15} />
        </a>
        <a
          href="https://x.com/radiumcoders"
          target="_blank"
          rel="noopener noreferrer"
          className={iconLinkClass}
          aria-label="X (Twitter)"
        >
          <XLogoIcon size={15} />
        </a>
        <a
          href="https://github.com/sponsors/radiumcoders"
          target="_blank"
          rel="noopener noreferrer"
          className="ml-auto inline-flex h-8 items-center gap-1.5 rounded-md px-2.5 text-[12px] font-medium text-sidebar-foreground/55 transition-colors hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring"
        >
          <HeartIcon size={12} weight="fill" />
          Sponsor
        </a>
      </div>
    </div>
  );
}

export function DocsSidebar({
  sections,
  counterparts,
  brand,
}: DocsSidebarProps) {
  const pathname = usePathname();
  const [open, setOpen] = useState(false);

  useEffect(() => {
    const rafId = window.requestAnimationFrame(() => {
      setOpen(false);
    });

    return () => window.cancelAnimationFrame(rafId);
  }, [pathname]);

  const framework = frameworkOf(pathname);
  const nav = (
    <DocsNav
      sections={sections[framework]}
      defaultPageUrl={`${DOCS_ROOT[framework]}/${DEFAULT_DOCS_SLUG}`}
    />
  );

  return (
    <>
      <aside className="sticky top-0 hidden h-dvh w-60 shrink-0 self-start text-foreground md:block">
        <DocsSidebarChrome brand={brand} counterparts={counterparts}>{nav}</DocsSidebarChrome>
      </aside>

      <Sheet open={open} onOpenChange={setOpen}>
        <SheetTrigger asChild>
          <Button
            type="button"
            variant="outline"
            size="icon"
            className="fixed top-4 left-4 z-50 rounded-md bg-background/90 text-foreground/70 shadow-sm backdrop-blur md:hidden"
            aria-label="Open menu"
          >
            <ListIcon size={16} />
          </Button>
        </SheetTrigger>
        <SheetContent
          side="left"
          className="w-72 border-border bg-background p-0 text-foreground"
          showCloseButton
        >
          <SheetTitle className="sr-only">Docs</SheetTitle>
          <DocsSidebarChrome brand={brand} counterparts={counterparts}>{nav}</DocsSidebarChrome>
        </SheetContent>
      </Sheet>
    </>
  );
}
