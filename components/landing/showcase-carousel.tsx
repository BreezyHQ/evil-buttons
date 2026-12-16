"use client";

import { ArrowUpRight, Check, Copy } from "@phosphor-icons/react";
import {
  AnimatePresence,
  motion,
  useReducedMotion,
  type Variants,
} from "motion/react";
import Link from "next/link";
import { type PointerEvent, useEffect, useRef, useState } from "react";
import { packageCommands } from "@/components/cli-block";
import { FitToContainer } from "@/components/landing/fit-to-container";
import { FEATURED_LABEL, GhostUser, ghostDemo } from "@/components/landing/ghost-user";
import { ShowcasePreview } from "@/components/landing/showcase-preview";
import { showcase, type ShowcaseEntry } from "@/components/landing/showcase";
import { type PackageManager, useConfig } from "@/hooks/use-config";
import { trackOutcome } from "@/lib/tracwell";
import { cn } from "@/lib/utils";

/** How long the carousel sits untouched before rotating, if the ghost can't play. */
const IDLE_MS = 3500;

/** Time for a new main card to slide in before the ghost reaches for it. */
const SETTLE_MS = 650;

/** Horizontal travel, in px, that turns a drag into a step. */
const SWIPE_PX = 40;

/** Pointers landing on these drive the button itself, so they never swipe. */
const INTERACTIVE =
  'button:not([data-carousel-step]), a, input, textarea, select, [role="slider"], [role="button"]';

const ease = [0.32, 0.72, 0, 1] as const;

/**
 * Slot offsets from the center card: 0 main, ±1 before/after, ±2 the outer
 * pair. ±3 are the off-stage spots cards enter from and exit to. The row is
 * flat: every card sits in the same plane at full size, one card width plus a
 * tight gap (about 12px) apart. `x` is in card widths.
 */
const slots = [
  { x: 0, opacity: 1 },
  { x: 1.03, opacity: 1 },
  { x: 2.06, opacity: 1 },
  { x: 3.09, opacity: 0 },
];

function slotStyle(offset: number) {
  const distance = Math.abs(offset);
  const side = Math.sign(offset);
  const slot = slots[distance];
  return {
    x: `${side * slot.x * 100}%`,
    opacity: slot.opacity,
    zIndex: 10 - distance,
  };
}

const cardVariants: Variants = {
  // `direction` is +1 when the row shifts left (next), -1 when it shifts right.
  enter: (direction: number) => slotStyle(3 * direction),
  exit: (direction: number) => slotStyle(-3 * direction),
};

function sleep(ms: number, signal: AbortSignal) {
  return new Promise<void>((resolve, reject) => {
    const timeout = window.setTimeout(resolve, ms);
    signal.addEventListener(
      "abort",
      () => {
        window.clearTimeout(timeout);
        reject(signal.reason);
      },
      { once: true },
    );
  });
}

/** A design-tool style cursor for the pretend visitor. */
function GhostCursor({ ref }: { ref: React.Ref<HTMLDivElement> }) {
  return (
    <div
      ref={ref}
      aria-hidden
      style={{ opacity: 0 }}
      className="group pointer-events-none absolute top-0 left-0 z-30 transition-opacity duration-300"
    >
      {/* The tailless multiplayer dart, tip at the top-left corner. */}
      <svg
        viewBox="0 0 18 18"
        className="block size-[18px] -translate-x-px -translate-y-px drop-shadow-[0_1px_2px_rgb(0_0_0/0.35)] transition-transform duration-100 group-data-pressed:scale-[0.85]"
        style={{ transformOrigin: "0 0" }}
      >
        <path
          d="M1.5 1.5 L16.5 5.6 L9.2 9.2 L5.6 16.5 Z"
          fill="var(--select)"
          stroke="white"
          strokeWidth="1.4"
          strokeLinejoin="round"
        />
      </svg>
    </div>
  );
}

function wrap(index: number) {
  return ((index % showcase.length) + showcase.length) % showcase.length;
}

function VariantPicker({
  variants,
  value,
  onChange,
}: {
  variants: readonly string[];
  value: string;
  onChange: (variant: string) => void;
}) {
  return (
    <div
      role="radiogroup"
      aria-label="Variant"
      className="chamfer flex items-center gap-0.5 bg-muted/60 p-0.5 [--cut:6px]"
    >
      {variants.map((variant) => (
        <button
          key={variant}
          type="button"
          role="radio"
          aria-checked={variant === value}
          onClick={() => onChange(variant)}
          className={cn(
            "chamfer h-6 px-2 text-xs font-medium capitalize transition-colors [--cut:4px] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
            variant === value
              ? "bg-background text-foreground shadow-sm"
              : "text-muted-foreground hover:text-foreground",
          )}
        >
          {variant}
        </button>
      ))}
    </div>
  );
}

const actionPill =
  "chamfer-frame inline-flex h-7 items-center gap-1.5 px-3 text-xs font-medium text-muted-foreground backdrop-blur-md transition-[color,transform] [--cut:6px] [--fill:color-mix(in_oklch,var(--background)_80%,transparent)] hover:-translate-y-px hover:text-foreground active:translate-y-0 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

function ShowcaseCard({
  item,
  category,
  packageManager,
}: {
  item: ShowcaseEntry;
  category?: string;
  packageManager: PackageManager;
}) {
  const [variant, setVariant] = useState(item.variants?.[0]);
  const [copied, setCopied] = useState(false);
  const copiedTimeout = useRef<number | undefined>(undefined);

  useEffect(() => () => window.clearTimeout(copiedTimeout.current), []);

  const copy = async () => {
    const command = `${packageCommands[packageManager]} @evilbuttons/${item.registryName}`;
    try {
      await navigator.clipboard.writeText(command);
    } catch {
      return;
    }
    setCopied(true);
    trackOutcome("install_command_copied", {
      source: "landing_carousel",
      registry_name: item.registryName,
      package_manager: packageManager,
    });
    window.clearTimeout(copiedTimeout.current);
    copiedTimeout.current = window.setTimeout(() => setCopied(false), 1500);
  };

  return (
    <article className="chamfer flex h-full flex-col bg-muted p-1 [--cut:14px] dark:bg-[color-mix(in_oklch,var(--muted)_45%,var(--background))]">
      <header className="flex h-9 shrink-0 items-center justify-between gap-3 pr-1 pl-2.5">
        <h3 className="truncate text-sm font-medium">{item.name}</h3>
      </header>
      <div className="chamfer-frame min-h-0 flex-1 overflow-hidden [--cut:11px]">
        <div className="relative h-full px-6 pt-8 pb-14">
          {category ? (
            <span className="absolute top-3 left-3 font-mono text-[10px] tracking-[0.18em] text-muted-foreground uppercase">
              {category}
            </span>
          ) : null}
          {item.variants && variant ? (
            <div className="absolute top-2 right-2 z-10">
              <VariantPicker
                variants={item.variants}
                value={variant}
                onChange={setVariant}
              />
            </div>
          ) : null}
          {/* Live buttons keep their own type, not the landing's display face. */}
          <FitToContainer key={variant} className="button-stage">
            <ShowcasePreview
              registryName={item.registryName}
              variant={variant}
            />
          </FitToContainer>
          <div className="absolute inset-x-0 bottom-3 z-10 flex justify-center gap-2">
            <Link href={item.href} className={actionPill}>
              Docs
              <ArrowUpRight className="size-3" />
            </Link>
            <button type="button" onClick={copy} className={actionPill}>
              {copied ? (
                <Check className="size-3" weight="bold" />
              ) : (
                <Copy className="size-3" />
              )}
              {copied ? "Copied" : "Copy command"}
            </button>
          </div>
        </div>
      </div>
    </article>
  );
}

/**
 * Five live cards — two before, the main one, two after. Left idle, the row drifts right:
 * the main card shrinks into the after slot, the before card grows into the
 * middle, and the next one slides in behind it. Between moves a pretend
 * visitor (the ghost cursor) tries the main button. Hovering or focusing the
 * stage holds the rotation and sends the ghost away; only the main card is
 * interactive.
 */
export function ShowcaseCarousel({
  categories,
}: {
  categories: Record<string, string | undefined>;
}) {
  const [{ active, direction }, setState] = useState({
    active: 0,
    direction: -1,
  });
  const [held, setHeld] = useState(false);
  const reducedMotion = useReducedMotion();
  const { packageManager } = useConfig();
  const autoplay = !held && !reducedMotion;

  const step = (delta: number) =>
    setState((prev) => ({ active: wrap(prev.active + delta), direction: Math.sign(delta) }));

  const swipeStart = useRef<{ x: number; y: number } | null>(null);
  // Set when a drag ends on a side card, so its click doesn't step again.
  const swiped = useRef(false);

  const regionRef = useRef<HTMLDivElement>(null);
  const cursorRef = useRef<HTMLDivElement>(null);
  const ghostRef = useRef<GhostUser | null>(null);

  const onPointerDown = (event: PointerEvent) => {
    // The ghost's events are synthetic; only a real pointer swipes or holds.
    if (!event.isTrusted) return;
    swiped.current = false;
    if (event.button !== 0 || (event.target as Element).closest(INTERACTIVE)) return;
    swipeStart.current = { x: event.clientX, y: event.clientY };
  };

  const onPointerUp = (event: PointerEvent) => {
    if (!event.isTrusted) return;
    const start = swipeStart.current;
    swipeStart.current = null;
    if (!start) return;
    const dx = event.clientX - start.x;
    const dy = event.clientY - start.y;
    if (Math.abs(dx) < SWIPE_PX || Math.abs(dx) < Math.abs(dy)) return;
    swiped.current = true;
    step(dx < 0 ? 1 : -1);
  };

  // Restarts on every move: the new main card settles, the ghost tries its
  // button, then the row moves on. Without a ghost it's a plain idle timer.
  useEffect(() => {
    if (!autoplay) return;
    const controller = new AbortController();
    const { signal } = controller;
    const region = regionRef.current;
    const cursor = cursorRef.current;
    (async () => {
      await sleep(SETTLE_MS, signal);
      const stage = region?.querySelector<HTMLElement>("[data-main] .button-stage");
      if (region && cursor && stage) {
        ghostRef.current ??= new GhostUser(cursor, region);
        await ghostRef.current.run(stage, ghostDemo(showcase[active].registryName), signal);
        await sleep(300, signal);
      } else {
        await sleep(IDLE_MS - SETTLE_MS, signal);
      }
      step(-1);
    })().catch(() => {});
    return () => controller.abort();
  }, [autoplay, active]);

  const visible = [-2, -1, 0, 1, 2].map((offset) => ({
    offset,
    item: showcase[wrap(active + offset)],
  }));

  return (
    <div className="relative h-full w-full">
      <div
        ref={regionRef}
        role="region"
        aria-roledescription="carousel"
        aria-label="Button showcase"
        onPointerEnter={(event) => event.isTrusted && setHeld(true)}
        onPointerLeave={(event) => event.isTrusted && setHeld(false)}
        onPointerDown={onPointerDown}
        onPointerUp={onPointerUp}
        onPointerCancel={() => (swipeStart.current = null)}
        onFocus={() => setHeld(true)}
        onBlur={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget)) setHeld(false);
        }}
        className="relative mx-auto grid h-full w-[min(26rem,calc(100vw-3rem))] touch-pan-y grid-rows-[minmax(0,1fr)] items-center select-none"
      >
        <AnimatePresence initial={false} custom={direction}>
          {visible.map(({ offset, item }) => {
            const main = offset === 0;

            return (
              <motion.div
                key={item.registryName}
                custom={direction}
                variants={cardVariants}
                initial="enter"
                animate={slotStyle(offset)}
                exit="exit"
                transition={{ duration: 0.6, ease }}
                style={{ transformOrigin: "50% 50%" }}
                className="relative h-full max-h-[25rem] [grid-area:1/1]"
                aria-hidden={!main}
                data-main={main || undefined}
              >
                {/* The featured card is a labelled region, so the ghost's agent
                    steps can name its buttons as "Featured button > Save". */}
                <div
                  inert={!main}
                  role={main ? "group" : undefined}
                  aria-label={main ? FEATURED_LABEL : undefined}
                  className="h-full"
                >
                  <ShowcaseCard
                    item={item}
                    category={categories[item.href]}
                    packageManager={packageManager}
                  />
                </div>
                {!main ? (
                  <button
                    type="button"
                    tabIndex={-1}
                    data-carousel-step
                    onClick={() => {
                      if (!swiped.current) step(offset);
                    }}
                    className="chamfer absolute inset-0 cursor-pointer [--cut:14px]"
                    aria-label={`Show ${item.name}`}
                  />
                ) : null}
              </motion.div>
            );
          })}
        </AnimatePresence>
        <GhostCursor ref={cursorRef} />
      </div>
    </div>
  );
}
