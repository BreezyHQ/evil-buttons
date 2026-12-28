"use client";

import {
  ArrowRight,
  GithubLogo,
  Moon,
  Star,
  Sun,
} from "@phosphor-icons/react";
import Link from "@/components/link";
import { motion, useReducedMotion } from "motion/react";
import {
  type PointerEvent,
  type ReactNode,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { HeroShader } from "@/components/landing/hero-shader";
import { LandingFooter } from "@/components/landing/landing-footer";
import { BreezyLabsLogo } from "@/components/breezy-labs";
import { ShowcaseCarousel } from "@/components/landing/showcase-carousel";
import { showcase } from "@/components/landing/showcase";
import { SponsorRibbon } from "@/components/landing/sponsor-ribbon";
import { BackedByShadcnLabs } from "@/components/shadcn-labs";
import { useAppTheme } from "@/hooks/use-app-theme";
import { siteConfig } from "@/lib/seo";
import { toggleTheme } from "@/lib/theme-preference";
// Imported so its URL changes with the file; a cached old logo can't linger.
// no-inline: one cached file shared by every page instead of a copy in the HTML.
import logo from "@/assets/img/logo-28.webp?no-inline";

type LandingPageProps = {
  /** Sections below the first screen, rendered on the server. */
  children?: ReactNode;
  /** GitHub stars, refreshed with the page; null when GitHub didn't answer. */
  stars?: number | null;
};

const compact = new Intl.NumberFormat("en", { notation: "compact", maximumFractionDigits: 1 });

const navLinks = [
  { label: "Docs", href: "/docs" },
  { label: "Stats", href: "/stats" },
];

const navIcon =
  "chamfer inline-flex size-8 items-center justify-center text-muted-foreground [--cut:5px] transition-colors hover:bg-foreground/5 hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

export function Navbar() {
  const isDark = useAppTheme() === "dark";

  return (
    <header className="shrink-0 font-display">
      <nav className="mx-auto flex h-16 max-w-6xl items-center justify-between px-4 sm:px-6">
        {/* Lab / project, like a breadcrumb: the mark leads to the lab. */}
        <div className="flex items-center gap-2 whitespace-nowrap sm:gap-2.5">
          <a
            href={siteConfig.org.url}
            target="_blank"
            rel="noreferrer"
            aria-label={siteConfig.org.name}
            title={siteConfig.org.name}
            className="transition-opacity hover:opacity-80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          >
            <BreezyLabsLogo className="size-7" />
          </a>
          <span aria-hidden className="text-lg font-light text-muted-foreground/50">
            /
          </span>
          <Link
            href="/"
            className="flex items-center gap-2 transition-opacity hover:opacity-80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          >
            <img src={logo} alt="" width={28} height={28} decoding="async" className="size-7" />
            <span className="text-base font-semibold tracking-tight">Evil Buttons</span>
          </Link>
        </div>
        <div className="flex items-center gap-1">
          {navLinks.map((link) => (
            <Link
              key={link.href}
              href={link.href}
              className="chamfer inline-flex h-8 items-center px-2.5 text-sm font-medium text-muted-foreground transition-colors [--cut:5px] hover:bg-foreground/5 hover:text-foreground"
            >
              {link.label}
            </Link>
          ))}
          <Link
            href={siteConfig.gpui}
            title="Evil Buttons for GPUI (Rust)"
            // No room beside the theme toggle on phones; the footer links it there.
            className="chamfer hidden h-8 items-center px-2.5 text-sm font-medium [--cut:5px] text-muted-foreground transition-colors hover:bg-foreground/5 hover:text-foreground sm:inline-flex"
          >
            GPUI
          </Link>
          <a
            href={siteConfig.github}
            target="_blank"
            rel="noreferrer"
            aria-label="GitHub"
            className={navIcon}
          >
            <GithubLogo className="size-4" />
          </a>
          <button
            type="button"
            onClick={toggleTheme}
            aria-label={isDark ? "Switch to light mode" : "Switch to dark mode"}
            className={navIcon}
          >
            {isDark ? <Sun className="size-4" /> : <Moon className="size-4" />}
          </button>
        </div>
      </nav>
    </header>
  );
}

/**
 * The shadcn/ui mark on a small graphite keycap, tipped a few degrees inline in
 * the headline (it echoes the keycap logo), with chamfered corners like Chakra
 * Petch. Sized in em so it tracks the headline; straightens on hover.
 */
function ShadcnChip() {
  return (
    // overflow-hidden makes the box's bottom edge its baseline, so align
    // centers the tile on the capitals instead of hanging off the SVG's baseline.
    <span
      aria-hidden
      className="mr-[0.2em] inline-block size-[0.76em] -rotate-[8deg] overflow-hidden align-[-0.04em] transition-transform duration-500 ease-[cubic-bezier(0.34,1.4,0.64,1)] hover:rotate-0 motion-reduce:transition-none"
    >
      <span className="chamfer flex size-full items-center justify-center bg-foreground text-background [--cut:0.18em]">
        <svg viewBox="0 0 256 256" fill="none" className="size-[0.5em]">
          <line x1="208" y1="128" x2="128" y2="208" stroke="currentColor" strokeLinecap="round" strokeWidth="30" />
          <line x1="192" y1="40" x2="40" y2="192" stroke="currentColor" strokeLinecap="round" strokeWidth="30" />
        </svg>
      </span>
    </span>
  );
}

const handleCorners = [
  "-top-[4px] -left-[4px]",
  "-top-[4px] -right-[4px]",
  "-bottom-[4px] -left-[4px]",
  "-right-[4px] -bottom-[4px]",
];

type Box = { x: number; y: number; width: number; height: number };

/**
 * A word in the headline the selection can land on. `data-select` marks it;
 * the default one is where the selection rests.
 */
function Word({ children, rest }: { children: ReactNode; rest?: boolean }) {
  return (
    <span data-select={rest ? "rest" : ""} className="inline-block">
      {children}
    </span>
  );
}

/**
 * A design-tool selection over the headline: a 1px blue box with a faint
 * diagonal hatch and square handles on the corners. It rests on "buttons",
 * springs to whichever word the mouse is over, and returns when the mouse
 * leaves the headline. Decorative only.
 */
function SelectableHeadline({ children, className }: { children: ReactNode; className?: string }) {
  const ref = useRef<HTMLHeadingElement>(null);
  const [target, setTarget] = useState<HTMLElement | null>(null);
  const [box, setBox] = useState<Box | null>(null);
  const reducedMotion = useReducedMotion();

  // Measures the target word (or the resting one) against the headline. The
  // box runs a little wider on the right than the left and stops just above
  // the descender line, which centers it on the glyphs optically.
  const measure = () => {
    const root = ref.current;
    const word = target ?? root?.querySelector<HTMLElement>('[data-select="rest"]');
    if (!root || !word) return;
    const outer = root.getBoundingClientRect();
    const rect = word.getBoundingClientRect();
    const em = parseFloat(getComputedStyle(root).fontSize);
    const next = {
      x: Math.round(rect.left - outer.left - 0.05 * em),
      y: Math.round(rect.top - outer.top),
      width: Math.round(rect.width + 0.18 * em),
      height: Math.round(rect.height - 0.05 * em),
    };
    setBox((prev) =>
      prev &&
      prev.x === next.x &&
      prev.y === next.y &&
      prev.width === next.width &&
      prev.height === next.height
        ? prev
        : next,
    );
  };
  const measureRef = useRef(measure);
  useLayoutEffect(() => {
    measureRef.current = measure;
  });
  // eslint-disable-next-line react-hooks/exhaustive-deps -- measure reads target
  useLayoutEffect(() => measure(), [target]);

  // Re-measure when the headline reflows: resizes and the webfont arriving.
  useEffect(() => {
    const root = ref.current;
    if (!root) return;
    const observer = new ResizeObserver(() => measureRef.current());
    observer.observe(root);
    document.fonts?.ready.then(() => measureRef.current());
    return () => observer.disconnect();
  }, []);

  const onPointerOver = (event: PointerEvent) => {
    if (event.pointerType === "touch") return;
    const word = (event.target as Element).closest<HTMLElement>("[data-select]");
    if (word) setTarget(word);
  };

  return (
    <h1
      ref={ref}
      onPointerOver={onPointerOver}
      onPointerLeave={() => setTarget(null)}
      className={`relative ${className ?? ""}`}
    >
      {box ? (
        <motion.span
          aria-hidden
          initial={false}
          animate={box}
          transition={
            reducedMotion ? { duration: 0 } : { type: "spring", stiffness: 520, damping: 40, mass: 0.7 }
          }
          className="select-box pointer-events-none absolute top-0 left-0 border border-(--select) bg-[repeating-linear-gradient(135deg,color-mix(in_oklch,var(--select)_28%,transparent)_0_1px,transparent_1px_7px)]"
        >
          {handleCorners.map((position) => (
            <span
              key={position}
              className={`absolute size-[7px] border border-(--select) bg-background ${position}`}
            />
          ))}
        </motion.span>
      ) : null}
      <span className="relative">{children}</span>
    </h1>
  );
}

// Square 2px dots every 6px in a faint foreground: rough-draft guide lines.
// Written out in full so Tailwind can find the classes.
const guideX =
  "h-px bg-[linear-gradient(to_right,color-mix(in_oklch,var(--foreground)_26%,transparent)_2px,transparent_2px)] bg-[length:6px_1px] bg-repeat-x";
const guideY =
  "w-px bg-[linear-gradient(to_bottom,color-mix(in_oklch,var(--foreground)_26%,transparent)_2px,transparent_2px)] bg-[length:1px_6px] bg-repeat-y";

/**
 * Dotted construction lines around the hero buttons, like a design-tool draft:
 * horizontals along their top and bottom edges running out across the hero,
 * verticals along each button's sides. They sit behind the buttons, so only
 * the extensions show, and fade out at the ends.
 */
function DraftGuides() {
  return (
    <div aria-hidden className="pointer-events-none absolute inset-0">
      {["top-0", "bottom-0"].map((edge) => (
        <span
          key={edge}
          className={`absolute ${edge} left-1/2 w-[min(100vw,72rem)] -translate-x-1/2 ${guideX} mask-[linear-gradient(to_right,transparent,black_30%,black_70%,transparent)]`}
        />
      ))}
      {["left-0", "left-[calc(50%-7px)]", "left-[calc(50%+6px)]", "right-0"].map((edge) => (
        <span
          key={edge}
          className={`absolute ${edge} -top-12 -bottom-12 ${guideY} mask-[linear-gradient(to_bottom,transparent,black_35%,black_65%,transparent)]`}
        />
      ))}
    </div>
  );
}

export function LandingPage({ children, stars }: LandingPageProps) {
  return (
    // <body> never scrolls, so the page is its own scroll container. Its
    // scrollbar is hidden like the docs', since a native one reads as a
    // grey rail beside the rounded frames.
    <div className="docs-scroll h-full overflow-y-auto bg-background font-display text-foreground">
      {/* First screen: full-bleed, and clips the carousel. */}
      <div className="relative isolate flex h-dvh flex-col overflow-hidden">
        <HeroShader className="pointer-events-none absolute inset-0 -z-10 size-full" />
        <SponsorRibbon />
        <Navbar />

        <section className="mx-auto flex max-w-4xl shrink-0 flex-col items-center px-4 pt-[clamp(0.75rem,5dvh,4rem)] text-center">
          <SelectableHeadline className="text-[2.6rem] leading-[1.02] font-medium tracking-[-0.045em] sm:text-6xl lg:text-7xl short:text-4xl short:sm:text-5xl short:lg:text-6xl">
            {/* Two lines from sm up; on phones "& GPUI" drops to a third. The chip
                and "shadcn/ui" never wrap apart. */}
            <span className="block">
              <Word>Animated</Word> <Word rest>buttons</Word>
            </span>
            <span className="block">
              <span className="whitespace-nowrap">
                <Word>for</Word> <ShadcnChip />
                <Word>shadcn/ui</Word>
              </span>{" "}
              <span className="whitespace-nowrap">
                <Word>&amp;</Word> <Word>GPUI</Word>
              </span>
            </span>
          </SelectableHeadline>
          <p className="mt-5 max-w-xl text-base text-balance text-muted-foreground sm:text-lg short:mt-3 short:text-sm short:sm:text-base">
            {showcase.length} interactive buttons for shadcn/ui and GPUI, with live previews and
            one-command installs.
          </p>

          <div className="relative mt-8 w-full max-w-md short:mt-5">
            <DraftGuides />
            <div className="relative grid grid-cols-2 gap-3">
              <Link
                href="/docs"
                className="inline-flex h-11 items-center justify-center gap-2 bg-primary px-3 text-sm font-medium whitespace-nowrap text-primary-foreground transition-colors hover:bg-primary/90 sm:px-5 short:h-10"
              >
                Browse components
                <ArrowRight className="size-4 max-[380px]:hidden" weight="bold" />
              </Link>
              {/* No border or fill: the dotted guides behind it draw its outline. */}
                <a
                  href={siteConfig.github}
                target="_blank"
                rel="noreferrer"
                className="inline-flex h-11 items-center justify-center gap-2 px-3 text-sm font-medium whitespace-nowrap text-foreground transition-colors hover:bg-foreground/5 sm:px-5 short:h-10"
              >
                <GithubLogo className="size-4" weight="bold" />
                View on GitHub
                {stars != null ? (
                  <span
                    aria-label={`${stars} stars`}
                    className="ml-1 inline-flex items-center gap-1 border-l border-foreground/15 pl-2.5 font-mono text-xs text-muted-foreground tabular-nums max-[380px]:hidden"
                  >
                    <Star aria-hidden className="size-3" weight="fill" />
                    {compact.format(stars)}
                  </span>
                ) : null}
              </a>
            </div>
          </div>
          {/* Same two columns as the buttons, so the draft guides divide the credits. */}
          <div className="mt-4 grid w-full max-w-md grid-cols-2 items-center justify-items-center gap-3 text-xs whitespace-nowrap text-muted-foreground short:mt-3">
            <BackedByShadcnLabs />
            <span>Apache 2.0 license</span>
          </div>
        </section>

        <section className="flex min-h-0 flex-1 pt-[clamp(1rem,5dvh,3.5rem)] pb-[clamp(0.75rem,3dvh,2rem)]">
          <ShowcaseCarousel />
        </section>
      </div>
      {children}
      <LandingFooter />
    </div>
  );
}
