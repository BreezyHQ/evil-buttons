"use client";

import Gravity, { MatterBody } from "@/components/physics/gravity";
import { ButtonPreview, isPreviewLoaded, preloadPreview } from "@/components/landing/previews";
import { showcase } from "@/components/landing/showcase";
import { ThemeToggle } from "@/components/theme-toggle";
import { siteConfig } from "@/lib/seo";
import { ArrowUpRight } from "@phosphor-icons/react";
import logo from "@/assets/img/logo-40.webp?no-inline";
import Link from "@/components/link";
import { useEffect, useState } from "react";

const matterOptions = {
  friction: 0.45,
  restitution: 0.3,
  density: 0.001,
  isStatic: false,
} as const;

function getDropPosition(index: number) {
  const cols = 6;
  const col = index % cols;
  const row = Math.floor(index / cols);
  const x = `${6 + (col / Math.max(cols - 1, 1)) * 88}%`;
  const y = `${-8 - row * 12}%`;
  const angle = ((index * 41) % 56) - 28;

  return { x, y, angle };
}

type HeroSectionProps = {
  trapped?: boolean;
};

export function HeroSection({ trapped = false }: HeroSectionProps) {
  // Gravity measures each button once, when it mounts, so it waits for all of them.
  const [ready, setReady] = useState(false);

  useEffect(() => {
    let mounted = true;
    Promise.allSettled(showcase.map((item) => preloadPreview(item.registryName))).then(() => {
      if (mounted) setReady(true);
    });
    return () => {
      mounted = false;
    };
  }, []);

  return (
    <div className="relative h-dvh overflow-hidden bg-background text-foreground">
      <div className="pointer-events-none relative z-10 flex flex-col gap-4 px-4 py-4 sm:px-6 sm:py-5">
        <div className="flex items-start justify-between gap-4">
          <div className="space-y-2">
            {trapped ? (
              <div className="inline-flex items-center gap-2 opacity-85">
                <img
                  src={logo}
                  alt="Evil Buttons"
                  width={40}
                  height={40}
                  className="h-auto w-9 sm:w-10"
                />
                <span className="font-display text-base font-semibold tracking-tight sm:text-lg">
                  Evil Buttons
                </span>
              </div>
            ) : (
              <Link
                href="/"
                className="pointer-events-auto inline-flex items-center gap-2 transition-opacity hover:opacity-85"
              >
                <img
                  src={logo}
                  alt="Evil Buttons"
                  width={40}
                  height={40}
                  className="h-auto w-9 sm:w-10"
                />
                <span className="font-display text-base font-semibold tracking-tight sm:text-lg">
                  Evil Buttons
                </span>
              </Link>
            )}
            <p className="max-w-md text-sm text-muted-foreground sm:text-base">
              {trapped ? "You clicked it. There is no undo." : siteConfig.tagline}
            </p>
          </div>

          <div className="pointer-events-auto flex shrink-0 items-center gap-2 sm:gap-3">
            <ThemeToggle />
            {!trapped ? (
              <Link
                href="/docs"
                className="inline-flex items-center gap-1 text-sm font-medium text-muted-foreground transition-colors hover:text-foreground"
              >
                Docs
                <ArrowUpRight className="size-3.5" />
              </Link>
            ) : null}
          </div>
        </div>
      </div>

      {ready ? (
        <Gravity
          gravity={{ x: 0, y: 1 }}
          addTopWall={false}
          grabCursor={false}
          className="inset-0"
        >
          {showcase.map((item, index) => {
            // One that failed to load would be a body with no size.
            if (!isPreviewLoaded(item.registryName)) return null;
            const { x, y, angle } = getDropPosition(index);

            return (
              <MatterBody
                key={item.registryName}
                x={x}
                y={y}
                angle={angle}
                matterBodyOptions={matterOptions}
              >
                <div className="origin-center scale-[0.82] sm:scale-90">
                  <ButtonPreview registryName={item.registryName} />
                </div>
              </MatterBody>
            );
          })}
        </Gravity>
      ) : null}

      <footer className="pointer-events-none absolute inset-x-0 bottom-0 z-10 flex items-center justify-between gap-3 px-4 py-3 sm:px-6">
        <p className="font-mono text-[10px] uppercase tracking-[0.15em] text-muted-foreground sm:text-[11px] sm:tracking-[0.2em]">
          {trapped ? "no escape" : `${showcase.length} components`}
        </p>
        {!trapped ? (
          <div className="pointer-events-auto flex items-center gap-3 sm:gap-4">
            <a
              href={siteConfig.github}
              target="_blank"
              rel="noreferrer"
              className="text-xs font-medium text-muted-foreground transition-colors hover:text-foreground sm:text-sm"
            >
              GitHub
            </a>
          </div>
        ) : (
          <p className="font-mono text-[10px] uppercase tracking-[0.15em] text-muted-foreground sm:text-[11px] sm:tracking-[0.2em]">
            nice try
          </p>
        )}
      </footer>
    </div>
  );
}