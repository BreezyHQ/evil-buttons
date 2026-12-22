"use client";

import * as React from "react";
import { Button } from "@ui-sdk/react/button";
import {
  animate,
  motion,
  useMotionValue,
  useReducedMotion,
  useTransform,
  type AnimationPlaybackControls,
  type MotionValue,
  type ValueAnimationTransition,
} from "motion/react";
import { cn } from "@/lib/utils";

export interface StarThiefButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  /** Label used when no children are provided. */
  label?: React.ReactNode;
  /** Count before the visitor's own star. One is added while starred. Leave it out to show the star alone. */
  count?: number;
  /** Whether the star is stolen (controlled). */
  starred?: boolean;
  /** Whether the star starts out stolen (uncontrolled). */
  defaultStarred?: boolean;
  /** Fired with the next state when the button is clicked. */
  onStarredChange?: (starred: boolean) => void;
  /** How far outside the button the cursor starts to brighten the star, in pixels. */
  chargeRadius?: number;
}

/** The counter's star is drawn smaller than the one in the icon slot. */
const PERCH_SCALE = 12 / 18;

// mark-github from Octicons, MIT License, Copyright (c) GitHub Inc.
const GITHUB_MARK =
  "M8 0c4.42 0 8 3.58 8 8a8.013 8.013 0 0 1-5.45 7.59c-.4.08-.55-.17-.55-.38 0-.27.01-1.13.01-2.2 0-.75-.25-1.23-.54-1.48 1.78-.2 3.65-.88 3.65-3.95 0-.88-.31-1.59-.82-2.15.08-.2.36-1.02-.08-2.12 0 0-.67-.22-2.2.82-.64-.18-1.32-.27-2-.27-.68 0-1.36.09-2 .27-1.53-1.03-2.2-.82-2.2-.82-.44 1.1-.16 1.92-.08 2.12-.51.56-.82 1.28-.82 2.15 0 3.06 1.86 3.75 3.64 3.95-.23.2-.44.55-.51 1.07-.46.21-1.61.55-2.33-.66-.15-.24-.6-.83-1.23-.82-.67.01-.27.38.01.53.34.19.73.9.82 1.13.16.45.68 1.31 2.69.94 0 .67.01 1.3.01 1.49 0 .21-.15.45-.55.38A7.995 7.995 0 0 1 0 8c0-4.42 3.58-8 8-8Z";

/** A five-point star with softened points, the way moulded plastic comes out. */
function roundedStar(cx: number, cy: number, radius: number) {
  const points = Array.from({ length: 10 }, (_, i) => {
    const angle = ((-90 + i * 36) * Math.PI) / 180;
    const r = i % 2 ? radius * 0.5 : radius;
    return [cx + r * Math.cos(angle), cy + r * Math.sin(angle)];
  });
  const corner = (from: number[], to: number[], k: number) =>
    `${(from[0] + (to[0] - from[0]) * k).toFixed(2)} ${(from[1] + (to[1] - from[1]) * k).toFixed(2)}`;

  return `${points
    .map((point, i) => {
      const k = i % 2 ? 0.12 : 0.22;
      const start = corner(point, points[(i + 9) % 10], k);
      const end = corner(point, points[(i + 1) % 10], k);
      return `${i ? "L" : "M"}${start}Q${point[0].toFixed(2)} ${point[1].toFixed(2)} ${end}`;
    })
    .join("")}Z`;
}

const STAR = roundedStar(12, 12.9, 10.6);
/** How far the number slides to centre itself once the star beside it is gone. */
const NUMBER_SHIFT = -9;
/** A hint of green around the star. It runs out before it reaches a corner. */
const GLOW =
  "radial-gradient(circle 27px at var(--light-x, 80%) 50%, rgb(134 239 152 / 0.2), rgb(134 239 152 / 0.07) 50%, transparent)";
/** Plain light on the black face, under the cursor. */
const SHEEN =
  "radial-gradient(110px 60px at var(--lamp-x, 50%) var(--lamp-y, 0%), rgb(255 255 255 / 0.13), rgb(255 255 255 / 0.04) 50%, transparent)";

export const StarThiefButton = React.forwardRef<
  HTMLButtonElement,
  StarThiefButtonProps
>(
  (
    {
      children,
      label = "Star on GitHub",
      count,
      starred: starredProp,
      defaultStarred = false,
      onStarredChange,
      chargeRadius = 90,
      onClick,
      className,
      disabled,
      type = "button",
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion() ?? false;
    const [starredState, setStarredState] = React.useState(defaultStarred);
    const starred = starredProp ?? starredState;

    // What the counter shows trails behind the real state while the heist plays.
    const [looted, setLooted] = React.useState(starred);

    // The light layer fills the button, so it is also what the button is measured by.
    const glowRef = React.useRef<HTMLSpanElement>(null);
    const slotRef = React.useRef<HTMLSpanElement>(null);
    const perchRef = React.useRef<HTMLSpanElement>(null);
    const previousRef = React.useRef(starred);
    const catX = useMotionValue(0);
    const catY = useMotionValue(0);
    const catRotate = useMotionValue(0);
    const catScaleX = useMotionValue(1);
    const catScaleY = useMotionValue(1);
    const catOpacity = useMotionValue(starred ? 0 : 1);
    const lootX = useMotionValue(0);
    const lootY = useMotionValue(0);
    const lootRotate = useMotionValue(0);
    const lootScale = useMotionValue(1);
    const lootOpacity = useMotionValue(starred ? 1 : 0);
    const perched = useMotionValue(starred ? 0 : 1);
    const stolen = useTransform(perched, [0, 1], [1, 0]);
    const missing = useTransform(perched, [0, 1], [0.3, 0]);
    const numberX = useMotionValue(starred ? NUMBER_SHIFT : 0);
    const dark = useMotionValue(0);
    const pulse = useMotionValue(0);

    // The glow is wherever the star is, even halfway through a leap.
    React.useEffect(() => {
      const glow = glowRef.current;
      const slot = slotRef.current;
      const perch = perchRef.current;
      if (!glow || !slot || !perch) return;

      const place = () => {
        const box = glow.getBoundingClientRect();
        const zoom = box.width / glow.offsetWidth || 1;
        const home = (perched.get() ? perch : slot).getBoundingClientRect();
        const x = (home.left + home.width / 2 - box.left) / zoom;
        glow.style.setProperty(
          "--light-x",
          `${(perched.get() ? x : x + lootX.get()).toFixed(1)}px`,
        );
      };

      place();
      const observer = new ResizeObserver(place);
      observer.observe(glow);
      const unsubscribe = [perched.on("change", place), lootX.on("change", place)];
      return () => {
        observer.disconnect();
        unsubscribe.forEach((off) => off());
      };
    }, [lootX, perched]);

    // The star glows like phosphor: it charges while the cursor is near, then
    // fades with second-order decay, quickly at first and then lingering. It
    // knows what the cursor is for, though, and shies away from it.
    React.useEffect(() => {
      const glow = glowRef.current;
      const perch = perchRef.current;
      if (!glow || !perch) return;
      let frame = 0;
      let last = 0;
      let charge = 0;
      let leanX = 0;
      let leanY = 0;
      let pointer: { x: number; y: number } | null = null;

      const reach = () => {
        if (!pointer || disabled) return 0;
        const rect = glow.getBoundingClientRect();
        const dx = Math.max(rect.left - pointer.x, 0, pointer.x - rect.right);
        const dy = Math.max(rect.top - pointer.y, 0, pointer.y - rect.bottom);
        const distance = Math.hypot(dx, dy);
        // On the button is always in reach, even with a radius of 0.
        if (distance === 0) return 1;
        return chargeRadius > 0 ? Math.max(0, 1 - distance / chargeRadius) : 0;
      };

      const tick = (now: number) => {
        const dt = Math.min(0.05, (now - last) / 1000);
        last = now;
        const lamp = reach();
        charge +=
          lamp > 0
            ? lamp * (1 - charge) * (dt / 0.35)
            : -(0.9 * charge * charge + 0.04) * dt;
        charge = Math.min(1, Math.max(0, charge));

        let wantX = 0;
        let wantY = 0;
        if (pointer && lamp > 0) {
          const box = glow.getBoundingClientRect();
          glow.style.setProperty("--lamp-x", `${(pointer.x - box.left).toFixed(1)}px`);
          glow.style.setProperty("--lamp-y", `${(pointer.y - box.top).toFixed(1)}px`);
          if (!reduceMotion) {
            const home = perch.getBoundingClientRect();
            const awayX = home.left + home.width / 2 - pointer.x;
            const awayY = home.top + home.height / 2 - pointer.y;
            const distance = Math.hypot(awayX, awayY) || 1;
            const fear = Math.max(0, 1 - distance / 110);
            wantX = (awayX / distance) * fear * 2.4 + Math.sin(now / 21) * fear * 0.5;
            wantY = (awayY / distance) * fear * 2.4 + Math.cos(now / 17) * fear * 0.5;
          }
        }
        const follow = 1 - Math.exp(-dt / 0.05);
        leanX += (wantX - leanX) * follow;
        leanY += (wantY - leanY) * follow;
        perch.style.translate = `${leanX.toFixed(2)}px ${leanY.toFixed(2)}px`;
        glow.style.setProperty("--charge", charge.toFixed(3));
        perch.style.setProperty("--charge", charge.toFixed(3));

        const resting = lamp === 0 && charge === 0 && Math.hypot(leanX, leanY) < 0.02;
        frame = resting ? 0 : requestAnimationFrame(tick);
      };

      const wake = () => {
        if (frame) return;
        last = performance.now();
        frame = requestAnimationFrame(tick);
      };
      const onMove = (event: PointerEvent) => {
        if (event.pointerType === "touch") return;
        pointer = { x: event.clientX, y: event.clientY };
        if (reach() > 0) wake();
      };
      const onLeave = () => {
        pointer = null;
      };

      const root = document.documentElement;
      window.addEventListener("pointermove", onMove, { passive: true });
      root.addEventListener("pointerleave", onLeave);
      return () => {
        cancelAnimationFrame(frame);
        // Nothing is left to fade these out, so don't leave them stuck partway.
        glow.style.removeProperty("--charge");
        perch.style.removeProperty("--charge");
        perch.style.translate = "";
        window.removeEventListener("pointermove", onMove);
        root.removeEventListener("pointerleave", onLeave);
      };
    }, [chargeRadius, disabled, reduceMotion]);

    // Played when the state really changes, so a controlled parent that refuses
    // the change never sees the cat move.
    React.useEffect(() => {
      if (previousRef.current === starred) return;
      previousRef.current = starred;

      let cancelled = false;
      const running: AnimationPlaybackControls[] = [];
      const play = (
        value: MotionValue<number>,
        to: number | number[],
        options: ValueAnimationTransition<number>,
      ) => {
        const controls = animate(value, to, options);
        running.push(controls);
        return controls;
      };
      /** Everything exactly where it belongs for the given state. */
      const settle = (taken: boolean) => {
        [catX, catY, catRotate, lootX, lootY, lootRotate, dark].forEach((v) => v.set(0));
        [catScaleX, catScaleY, lootScale].forEach((v) => v.set(1));
        catOpacity.set(taken ? 0 : 1);
        lootOpacity.set(taken ? 1 : 0);
        perched.set(taken ? 0 : 1);
        numberX.set(taken ? NUMBER_SHIFT : 0);
      };
      /** From the icon slot to the star, in the button's own pixels. */
      const route = () => {
        const glow = glowRef.current;
        const from = slotRef.current?.getBoundingClientRect();
        const to = perchRef.current?.getBoundingClientRect();
        if (!glow || !from || !to) return { x: 0, y: 0 };
        const zoom = glow.getBoundingClientRect().width / glow.offsetWidth || 1;
        return {
          x: (to.left + to.width / 2 - from.left - from.width / 2) / zoom,
          y: (to.top + to.height / 2 - from.top - from.height / 2) / zoom,
        };
      };

      const heist = async () => {
        const { x, y } = route();

        // Lights out. The cat crouches, eyes on the prize.
        play(dark, 1, { duration: 0.16 });
        play(catScaleX, 1.14, { duration: 0.17, ease: "easeOut" });
        play(catX, -2, { duration: 0.17, ease: "easeOut" });
        await play(catScaleY, 0.74, { duration: 0.17, ease: "easeOut" });
        if (cancelled) return;

        // Over the label in one somersault.
        const leap = 0.36;
        play(catScaleX, 1, { duration: 0.1 });
        play(catScaleY, 1, { duration: 0.1 });
        play(catRotate, 360, { duration: leap, ease: [0.3, 0.1, 0.6, 1] });
        play(catY, [0, -15, y], { duration: leap, times: [0, 0.48, 1], ease: ["easeOut", "easeIn"] });
        await play(catX, x, { duration: leap, ease: [0.35, 0.1, 0.65, 0.95] });
        if (cancelled) return;

        // Got it.
        perched.set(0);
        lootX.set(x);
        lootY.set(y);
        lootScale.set(PERCH_SCALE);
        lootOpacity.set(1);
        play(catScaleX, [1.22, 1], { duration: 0.13 });
        await play(catScaleY, [0.78, 1], { duration: 0.13 });
        if (cancelled) return;

        // And back again with the goods, while the number takes the free space.
        play(numberX, NUMBER_SHIFT, { type: "spring", stiffness: 300, damping: 26 });
        const back = { duration: leap, ease: [0.35, 0.1, 0.65, 0.95] } as const;
        const arc = { duration: leap, times: [0, 0.48, 1], ease: ["easeOut", "easeIn"] } as const;
        play(catRotate, 0, back);
        play(catY, [y, -15, 0], { ...arc, ease: [...arc.ease], times: [...arc.times] });
        play(lootY, [y, -15, 0], { ...arc, ease: [...arc.ease], times: [...arc.times] });
        play(lootScale, 0.72, back);
        play(lootX, 0, back);
        await play(catX, 0, back);
        if (cancelled) return;

        // The cat ducks behind the star, which settles into its new home.
        setLooted(true);
        play(catScaleX, 0.4, { duration: 0.16 });
        play(catScaleY, 0.4, { duration: 0.16 });
        play(catOpacity, 0, { duration: 0.16 });
        play(dark, 0, { duration: 0.6, ease: "easeOut" });
        play(pulse, [0, 1, 0], { duration: 0.9, times: [0, 0.2, 1], ease: "easeOut" });
        play(lootRotate, [-24, 10, 0], { duration: 0.45 });
        await play(lootScale, [0.72, 1.28, 1], { duration: 0.45, ease: "easeOut" });
        if (!cancelled) settle(true);
      };

      const escape = async () => {
        setLooted(false);
        const { x, y } = route();
        play(numberX, 0, { type: "spring", stiffness: 300, damping: 26 });

        // The star wriggles loose...
        await play(lootRotate, [0, -20, 18, -14, 0], { duration: 0.3, ease: "easeInOut" });
        if (cancelled) return;

        // ...and bolts back to the counter, while the cat pops up too late.
        const flight = 0.4;
        play(catOpacity, 1, { duration: 0.1, delay: 0.08 });
        play(catScaleX, [0.4, 1.15, 1], { duration: 0.34, delay: 0.08 });
        play(catScaleY, [0.4, 1.15, 1], { duration: 0.34, delay: 0.08 });
        play(catRotate, [0, 16, 0], { duration: 0.6, delay: 0.2 });
        play(lootScale, PERCH_SCALE, { duration: flight });
        play(lootRotate, 216, { duration: flight, ease: "easeOut" });
        play(lootY, [0, -14, y], { duration: flight, times: [0, 0.45, 1], ease: ["easeOut", "easeIn"] });
        await play(lootX, x, { duration: flight, ease: [0.3, 0, 0.5, 1] });
        if (cancelled) return;
        perched.set(1);
        lootOpacity.set(0);
        await play(pulse, [0, 0.7, 0], { duration: 0.6, times: [0, 0.2, 1], ease: "easeOut" });
        if (!cancelled) settle(false);
      };

      // Started a frame late, so an effect that is torn down right away never plays.
      const start = requestAnimationFrame(() => {
        if (reduceMotion) {
          settle(starred);
          setLooted(starred);
        } else void (starred ? heist() : escape());
      });

      return () => {
        cancelled = true;
        cancelAnimationFrame(start);
        running.forEach((animation) => animation.stop());
        // Cut short: jump to the end of this one before the next begins.
        settle(starred);
        pulse.set(0);
        setLooted(starred);
      };
    }, [
      catOpacity, catRotate, catScaleX, catScaleY, catX, catY, dark,
      lootOpacity, lootRotate, lootScale, lootX, lootY, numberX, perched, pulse, reduceMotion, starred,
    ]);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (disabled || event.defaultPrevented) return;
      if (starredProp === undefined) setStarredState(!starred);
      onStarredChange?.(!starred);
    };

    const format = (stolen: boolean) =>
      ((count ?? 0) + (stolen ? 1 : 0)).toLocaleString("en-US");
    // Only two totals are ever shown, so both stay rendered and the digits roll
    // between them. There is always room for the longer one.
    const before = format(false);
    const after = format(true);
    const places = Math.max(before.length, after.length);
    const slack = places - (looted ? after : before).length;

    return (
      <Button
        ref={ref}
        type={type}
        disabled={disabled}
        aria-pressed={starred}
        onClick={handleClick}
        className={cn(
          "group/thief relative isolate inline-flex h-9 cursor-pointer items-center justify-center gap-2 rounded-[10px] pr-1 pl-3 text-sm font-medium whitespace-nowrap text-neutral-50 outline-none select-none",
          // Black, graded top to bottom, with one dark hairline.
          "bg-linear-to-b from-[#2c2c2e] via-[#18181a] to-[#0d0d0e] shadow-[0_0_0_1px_rgb(0_0_0/0.9)]",
          "transition-[scale] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)]",
          "active:scale-[0.97] active:duration-100 active:ease-out motion-reduce:active:scale-100",
          "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
          className,
        )}
        {...props}
      >
        {/* Light under the cursor, the blackout, and the glow around the star. */}
        <span
          ref={glowRef}
          aria-hidden
          className="pointer-events-none absolute inset-0 -z-10 overflow-hidden rounded-[inherit]"
        >
          <span
            className="absolute inset-0"
            style={{ backgroundImage: SHEEN, opacity: "var(--charge, 0)" }}
          />
          <motion.span className="absolute inset-0 bg-black/70" style={{ opacity: dark }} />
          <motion.span
            className="absolute inset-0"
            style={
              {
                backgroundImage: GLOW,
                "--stolen": stolen,
                "--pulse": pulse,
                opacity:
                  "calc(max(var(--stolen) * 0.65, var(--charge, 0) * 0.45) + var(--pulse) * 0.35)",
              } as React.ComponentProps<typeof motion.span>["style"]
            }
          />
        </span>

        {/* The icon slot, shared by the cat and whatever it brings back. */}
        <span ref={slotRef} aria-hidden className="relative z-10 size-4.5 flex-none">
          <motion.span
            className="absolute inset-0"
            style={{
              x: catX,
              y: catY,
              rotate: catRotate,
              scaleX: catScaleX,
              scaleY: catScaleY,
              opacity: catOpacity,
            }}
          >
            <svg
              viewBox="0 0 16 16"
              fill="currentColor"
              className="size-full overflow-visible transition-[rotate] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)] motion-safe:group-hover/thief:rotate-12"
            >
              {/* An outline in the button's own black: only shows when the cat leaps over a light page. */}
              <path d={GITHUB_MARK} stroke="#18181a" strokeWidth={1} paintOrder="stroke" strokeLinejoin="round" />
            </svg>
          </motion.span>
          <motion.span
            className="absolute inset-0"
            style={{
              x: lootX,
              y: lootY,
              rotate: lootRotate,
              scale: lootScale,
              opacity: lootOpacity,
            }}
          >
            <svg viewBox="0 0 24 24" className="size-full overflow-visible">
              <path
                d={STAR}
                fill="#b5efb0"
                stroke="#8fdc8f"
                strokeWidth={0.9}
                strokeLinejoin="round"
              />
            </svg>
          </motion.span>
        </span>

        <span className="relative">{children ?? label}</span>

        {/* The counter and its star. Once that is stolen, only the number is left. */}
        <span
          className={cn(
            "relative ml-1 inline-flex h-7 items-center gap-1.5 rounded-[7px] bg-white/[0.06] px-2 font-mono text-xs tabular-nums shadow-[inset_0_0_0_1px_rgb(255_255_255/0.05)]",
          )}
        >
          <span aria-hidden className="relative size-3 flex-none">
            {/* With no number to show, an outline keeps the spot from looking empty. */}
            {count === undefined ? (
              <motion.svg
                viewBox="0 0 24 24"
                className="absolute inset-0 size-full overflow-visible"
                style={{ opacity: missing }}
              >
                <path
                  d={STAR}
                  fill="none"
                  stroke="currentColor"
                  strokeWidth={1.8}
                  strokeLinejoin="round"
                />
              </motion.svg>
            ) : null}
            <span ref={perchRef} className="absolute inset-0">
              <motion.svg
                viewBox="0 0 24 24"
                className="size-full overflow-visible"
                style={{ opacity: perched }}
              >
                <path
                  d={STAR}
                  style={{
                    fill: "color-mix(in oklab, #b5efb0 calc(var(--charge, 0) * 100%), #d4d4d8)",
                  }}
                />
              </motion.svg>
            </span>
          </span>
          {count !== undefined ? (
            <>
              <span className="sr-only">{format(starred)} stars</span>
              <motion.span
                aria-hidden
                style={{ x: numberX }}
                className={cn(
                  "inline-flex h-6 overflow-hidden leading-6 transition-colors duration-500 mask-[linear-gradient(transparent,#000_28%,#000_72%,transparent)]",
                  looted ? "text-neutral-50" : "text-neutral-400",
                )}
              >
                <span
                  className="inline-flex transition-[translate] duration-300 ease-out motion-reduce:transition-none"
                  style={{ translate: `${-slack}ch` }}
                >
                  {Array.from({ length: places }, (_, i) => {
                    const place = places - i;
                    const from = before.at(-place) ?? "";
                    const to = after.at(-place) ?? "";
                    const transition = reduceMotion
                      ? { duration: 0 }
                      : {
                          type: "spring" as const,
                          stiffness: 380,
                          damping: 26,
                          delay: (place - 1) * 0.03,
                          opacity: { duration: 0.18, delay: (place - 1) * 0.03 },
                        };
                    return (
                      <span key={place} className="inline-grid w-[1ch]">
                        {from === to ? (
                          from
                        ) : (
                          <>
                            <motion.span
                              initial={false}
                              animate={{ y: looted ? "-80%" : "0%", opacity: looted ? 0 : 1 }}
                              transition={transition}
                              className="[grid-area:1/1]"
                            >
                              {from}
                            </motion.span>
                            <motion.span
                              initial={false}
                              animate={{ y: looted ? "0%" : "80%", opacity: looted ? 1 : 0 }}
                              transition={transition}
                              className="[grid-area:1/1]"
                            >
                              {to}
                            </motion.span>
                          </>
                        )}
                      </span>
                    );
                  })}
                </span>
              </motion.span>
            </>
          ) : null}
        </span>
      </Button>
    );
  },
);

StarThiefButton.displayName = "StarThiefButton";

export default StarThiefButton;
