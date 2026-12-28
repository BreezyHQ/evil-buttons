"use client";

import Link from "@/components/link";
import { useId, useLayoutEffect, useRef, useState } from "react";
import { HeroShader } from "@/components/landing/hero-shader";
import { siteConfig } from "@/lib/seo";

const LICENSE_URL = `${siteConfig.github}/blob/main/LICENSE`;

const legalLinks = [
  { label: "Sitemap", href: "/sitemap.xml" },
  { label: "robots.txt", href: "/robots.txt" },
  { label: "llms.txt", href: "/llms.txt" },
];

const smallText =
  "rounded-sm text-foreground/60 transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

/** Two-tone chip in the spirit of a license seal. */
function LicenseBadge() {
  return (
    <a
      href={LICENSE_URL}
      target="_blank"
      rel="noreferrer"
      className="inline-flex h-5 items-stretch overflow-hidden rounded-sm border border-foreground/15 font-mono text-[9px] font-medium tracking-[0.14em] uppercase focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
    >
      <span className="flex items-center bg-foreground px-1.5 text-background">Open source</span>
      <span className="flex items-center bg-background/40 px-1.5 text-foreground backdrop-blur-sm">
        Apache 2.0
      </span>
    </a>
  );
}

const WORDMARK = "Evil Buttons.";
/** How much of the glyph height shows above the footer's bottom edge. */
const VISIBLE = 0.58;
/** Room above the caps so the shader has a little air to rise into. */
const HEADROOM = 0.06;

/**
 * One line of type cut off by the footer's bottom edge. The letters are holes
 * in a background-colored sheet, so the hero shader shows through them; a
 * faint outline keeps them readable where the smoke is thin.
 */
function ShaderWordmark() {
  // useId output isn't always a valid url(#...) fragment; keep it plain.
  const maskId = `wordmark-${useId().replace(/[^a-zA-Z0-9_-]/g, "")}`;
  const textRef = useRef<SVGTextElement>(null);
  const [box, setBox] = useState({ width: 1000, ascent: 140 });

  useLayoutEffect(() => {
    const text = textRef.current;
    if (!text) return;
    const measure = () => {
      // SVG gives the advance width; canvas gives the glyphs' real cap height.
      const width = text.getComputedTextLength();
      const ctx = document.createElement("canvas").getContext("2d");
      if (!ctx || !width) return;
      const style = getComputedStyle(text);
      ctx.font = `${style.fontWeight} 200px ${style.fontFamily}`;
      const ascent = ctx.measureText(WORDMARK).actualBoundingBoxAscent;
      setBox((prev) =>
        Math.abs(prev.width - width) < 0.5 && Math.abs(prev.ascent - ascent) < 0.5
          ? prev
          : { width, ascent },
      );
    };
    measure();
    document.fonts.ready.then(measure);
  }, []);

  const top = box.ascent * (1 + HEADROOM);
  const viewBox = `0 ${-top} ${box.width} ${top}`;
  const shown = box.ascent * (VISIBLE + HEADROOM);
  const glyphs = { x: 0, y: 0, fontSize: 200 } as const;

  return (
    <div
      aria-hidden
      className="relative w-full overflow-hidden select-none"
      style={{ aspectRatio: `${box.width} / ${shown}` }}
    >
      {/* Three times taller than the strip, bottom-aligned: the smoke is densest
          near its bottom edge, so only that band lands behind the letters. */}
      <HeroShader className="pointer-events-none absolute inset-x-0 bottom-0 h-[300%] w-full" />
      <svg
        viewBox={viewBox}
        className="absolute top-0 left-0 block w-full overflow-visible font-semibold tracking-[-0.05em]"
        style={{ aspectRatio: `${box.width} / ${top}` }}
      >
        <defs>
          <mask id={maskId} maskUnits="userSpaceOnUse" x={-50} y={-top - 50} width={box.width + 100} height={top + 400}>
            <rect x={-50} y={-top - 50} width={box.width + 100} height={top + 400} fill="white" />
            <text {...glyphs} fill="black">
              {WORDMARK}
            </text>
          </mask>
        </defs>
        <rect
          x={-50}
          y={-top - 50}
          width={box.width + 100}
          height={top + 400}
          fill="var(--background)"
          mask={`url(#${maskId})`}
        />
        <text
          ref={textRef}
          {...glyphs}
          fill="none"
          stroke="currentColor"
          strokeWidth={1.25}
          className="text-foreground/20"
          vectorEffect="non-scaling-stroke"
        >
          {WORDMARK}
        </text>
      </svg>
      {/* Easter egg: a quiet link into the /drop trap, over "Evil". */}
      <Link
        href="/drop"
        tabIndex={-1}
        className="absolute inset-y-0 left-0 w-[30%] cursor-default"
      />
    </div>
  );
}

export function LandingFooter() {
  const year = new Date().getFullYear();

  return (
    // The same inset frame as the first screen. The gap is padding, not
    // margin: a scroll container drops its last child's bottom margin.
    <div className="p-1 sm:p-1.5">
      <footer className="relative isolate flex min-h-[16rem] flex-col overflow-hidden rounded-2xl border border-border sm:min-h-[22rem] sm:rounded-3xl">
        <div className="mx-auto w-full max-w-6xl px-4 sm:px-6">
          <div className="flex flex-col gap-3 pt-6 text-xs sm:flex-row sm:items-center sm:justify-between sm:pt-8">
            <p className="flex flex-wrap items-center gap-x-2 gap-y-1 text-foreground/60">
              <span>Evil Buttons © {year}</span>
              <span aria-hidden>·</span>
              <span>
                Built by{" "}
                <a href={siteConfig.author.url} target="_blank" rel="noreferrer" className={smallText}>
                  {siteConfig.author.name}
                </a>{" "}
                at{" "}
                <a href={siteConfig.org.url} target="_blank" rel="noreferrer" className={smallText}>
                  {siteConfig.org.name}
                </a>
              </span>
              <span aria-hidden>·</span>
              <span>
                Also for{" "}
                <Link href={siteConfig.gpui} className={smallText}>
                  GPUI
                </Link>
              </span>
            </p>
            <div className="flex flex-wrap items-center gap-x-2 gap-y-2">
              {legalLinks.map((link, index) => (
                <span key={link.label} className="flex items-center gap-2">
                  {index > 0 ? <span aria-hidden className="text-foreground/40">·</span> : null}
                  <a href={link.href} className={smallText}>
                    {link.label}
                  </a>
                </span>
              ))}
              <span className="ml-1">
                <LicenseBadge />
              </span>
            </div>
          </div>
        </div>
        <div className="mt-auto px-4 pt-16 sm:px-6">
          <ShaderWordmark />
        </div>
      </footer>
    </div>
  );
}
