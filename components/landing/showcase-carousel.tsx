"use client";

import {
  animate,
  AnimatePresence,
  motion,
  useInView,
  useMotionValue,
  useReducedMotion,
  type Variants,
} from "motion/react";
import Link from "@/components/link";
import { type MouseEvent, type PointerEvent, useEffect, useRef, useState } from "react";
import { FitToContainer } from "@/components/landing/fit-to-container";
import { FEATURED_LABEL, GhostUser, ghostDemo } from "@/components/landing/ghost-user";
import { ButtonPreview, preloadPreview } from "@/components/landing/previews";
import { showcase, type ShowcaseEntry } from "@/components/landing/showcase";
import { showcaseAround, wrapShowcase } from "@/components/landing/showcase-preload";

/** How long the carousel sits untouched before rotating, if the ghost can't play. */
const IDLE_MS = 3500;

/** Time for a new main card to slide in before the ghost reaches for it. */
const SETTLE_MS = 650;

/** Cards loaded past each end of the stage, so quick swipes don't outrun them. */
const AHEAD = [3, 4];

/** Horizontal travel, in px, that turns a drag into a step. */
const SWIPE_PX = 40;

/** Travel, in px, past which a press on a card was a drag and not a click. */
const DRAG_PX = 8;

/** Pointers landing on these drive the button itself, so they never swipe. */
const INTERACTIVE =
  'button, a:not([data-card-link]), input, textarea, select, [role="slider"], [role="button"]';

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

/**
 * One button on a bare card. The card itself is a link to the button's docs,
 * laid under the button: pressing the button uses it, pressing anywhere else
 * opens the page. The stage lets clicks through except right around the
 * button, so a miss, or a press while it is disabled, doesn't navigate.
 */
function ShowcaseCard({
  item,
  main,
  onOpen,
}: {
  item: ShowcaseEntry;
  main: boolean;
  onOpen: (event: MouseEvent) => void;
}) {
  return (
    <article className="chamfer h-full bg-muted p-1 [--cut:14px] dark:bg-[color-mix(in_oklch,var(--muted)_45%,var(--background))]">
      <div className="chamfer-frame h-full overflow-hidden transition-colors duration-200 [--cut:11px] has-[>a:hover]:[--frame:color-mix(in_oklch,var(--foreground)_35%,var(--border))]">
        <Link
          href={item.href}
          aria-label={`Open the ${item.name} docs`}
          data-card-link
          draggable={false}
          tabIndex={main ? undefined : -1}
          onClick={onOpen}
          className="chamfer absolute inset-px [--cut:11px] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
        />
        {/* The featured button is a labelled region, so the ghost's agent
            steps can name it as "Featured button > Save". */}
        <div
          inert={!main}
          role={main ? "group" : undefined}
          aria-label={main ? FEATURED_LABEL : undefined}
          className="pointer-events-none relative h-full p-6"
        >
          {/* Live buttons keep their own type, not the landing's display face. */}
          <FitToContainer className="button-stage [&>div]:pointer-events-auto">
            <ButtonPreview registryName={item.registryName} />
          </FitToContainer>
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
 * stage holds the rotation and sends the ghost away. Only the main button is
 * live, but every card opens its docs page when clicked; swipe to move the row.
 */
export function ShowcaseCarousel() {
  const [{ active, direction }, setState] = useState({
    active: 0,
    direction: -1,
  });
  const [held, setHeld] = useState(false);
  const reducedMotion = useReducedMotion();
  const regionRef = useRef<HTMLDivElement>(null);
  // Scrolled past, it stops: no buttons pressing themselves off screen.
  const inView = useInView(regionRef, { amount: 0.4 });
  const autoplay = inView && !held && !reducedMotion;

  const step = (delta: number) =>
    setState((prev) => ({ active: wrapShowcase(prev.active + delta), direction: Math.sign(delta) }));

  const swipeStart = useRef<{ x: number; y: number } | null>(null);
  // Set when a press turned into a drag, so its click doesn't open the docs.
  const dragged = useRef(false);

  // The row follows the pointer while it drags.
  const dragX = useMotionValue(0);
  const settle = () => {
    animate(dragX, 0, { duration: reducedMotion ? 0 : 0.6, ease });
  };

  const cursorRef = useRef<HTMLDivElement>(null);
  const ghostRef = useRef<GhostUser | null>(null);

  const onPointerDown = (event: PointerEvent) => {
    // The ghost's events are synthetic; only a real pointer swipes or holds.
    if (!event.isTrusted) return;
    dragged.current = false;
    if (event.button !== 0 || (event.target as Element).closest(INTERACTIVE)) return;
    dragX.stop();
    swipeStart.current = { x: event.clientX - dragX.get(), y: event.clientY };
  };

  const onPointerMove = (event: PointerEvent) => {
    const start = swipeStart.current;
    if (!event.isTrusted || !start) return;
    const dx = event.clientX - start.x;
    const region = event.currentTarget;
    if (!region.hasPointerCapture(event.pointerId)) {
      if (Math.abs(dx) <= DRAG_PX) return;
      // Captured only once it's a drag, so a plain click still reaches the link.
      region.setPointerCapture(event.pointerId);
    }
    dragX.set(dx);
  };

  const onPointerCancel = () => {
    swipeStart.current = null;
    settle();
  };

  const onPointerUp = (event: PointerEvent) => {
    if (!event.isTrusted) return;
    const start = swipeStart.current;
    swipeStart.current = null;
    if (!start) return;
    const dx = event.clientX - start.x;
    const dy = event.clientY - start.y;
    dragged.current = Math.hypot(dx, dy) > DRAG_PX;
    settle();
    if (Math.abs(dx) < SWIPE_PX || Math.abs(dx) < Math.abs(dy)) return;
    step(dx < 0 ? 1 : -1);
  };

  const onOpen = (event: MouseEvent) => {
    // `detail` is 0 for Enter, which opens the page whatever came before it.
    if (dragged.current && event.detail > 0) event.preventDefault();
  };

  useEffect(() => {
    for (const offset of AHEAD.flatMap((n) => [-n, n])) {
      preloadPreview(showcase[wrapShowcase(active + offset)].registryName).catch(() => {});
    }
  }, [active]);

  // Restarts on every move: the new main card settles, the ghost tries its
  // button, then the row moves on. Without a ghost it's a plain idle timer.
  useEffect(() => {
    if (!autoplay) return;
    const controller = new AbortController();
    const { signal } = controller;
    const region = regionRef.current;
    const cursor = cursorRef.current;
    (async () => {
      await Promise.all([
        sleep(SETTLE_MS, signal),
        preloadPreview(showcase[active].registryName).catch(() => {}),
      ]);
      const stage = region?.querySelector<HTMLElement>("[data-main] .button-stage");
      if (region && cursor && stage) {
        ghostRef.current ??= new GhostUser(cursor, region);
        await ghostRef.current.run(stage, ghostDemo(showcase[active].registryName), signal);
        await sleep(300, signal);
      } else {
        await sleep(IDLE_MS - SETTLE_MS, signal);
      }
      // The card about to slide in; a failed load doesn't stop the row.
      await preloadPreview(showcase[wrapShowcase(active - 3)].registryName).catch(() => {});
      if (!signal.aborted) step(-1);
    })().catch(() => {});
    return () => controller.abort();
  }, [autoplay, active]);

  const visible = showcaseAround(active);

  return (
    <div className="relative h-full w-full">
      <motion.div
        ref={regionRef}
        style={{ x: dragX }}
        role="region"
        aria-roledescription="carousel"
        aria-label="Button showcase"
        onPointerEnter={(event) => event.isTrusted && setHeld(true)}
        onPointerLeave={(event) => event.isTrusted && setHeld(false)}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        onPointerCancel={onPointerCancel}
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
                transition={{ duration: reducedMotion ? 0 : 0.6, ease }}
                style={{ transformOrigin: "50% 50%" }}
                className="relative h-full max-h-[25rem] [grid-area:1/1]"
                aria-hidden={!main}
                data-main={main || undefined}
              >
                <ShowcaseCard item={item} main={main} onOpen={onOpen} />
              </motion.div>
            );
          })}
        </AnimatePresence>
        <GhostCursor ref={cursorRef} />
      </motion.div>
    </div>
  );
}
