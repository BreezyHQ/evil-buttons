"use client";

import * as React from "react";
import { motion, MotionConfig, useReducedMotion } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface BlackHoleButtonProps
  extends Omit<React.ButtonHTMLAttributes<HTMLButtonElement>, "children"> {
  /** The label. Plain text only, since every letter falls in on its own. */
  label?: string;
  /** Label once everything is gone. */
  goneLabel?: React.ReactNode;
  /** Milliseconds before the label comes back. */
  resetAfter?: number;
  /** Fired on click, as the first letter falls. */
  onSwallow?: () => void;
}

type Phase = "idle" | "falling" | "gone";

/** The letters fall for this long, whatever the length of the label. */
const FALL_MS = 620;
const COLLAPSE_MS = 480;
const TOTAL = (FALL_MS + COLLAPSE_MS) / 1000;

export const BlackHoleButton = React.forwardRef<HTMLButtonElement, BlackHoleButtonProps>(
  (
    {
      label = "Delete forever",
      goneLabel = "Gone",
      resetAfter = 1500,
      onSwallow,
      onClick,
      className,
      disabled,
      type = "button",
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion() ?? false;
    const [phase, setPhase] = React.useState<Phase>("idle");
    // How far each letter is from the hole.
    const [drops, setDrops] = React.useState<number[]>([]);
    const holeRef = React.useRef<HTMLSpanElement>(null);
    const wordRef = React.useRef<HTMLSpanElement>(null);
    const letters = Array.from(label);

    React.useEffect(() => {
      if (phase === "idle") return;
      const timer = window.setTimeout(
        () => setPhase(phase === "falling" ? "gone" : "idle"),
        phase === "falling" ? TOTAL * 1000 : resetAfter,
      );
      return () => window.clearTimeout(timer);
    }, [phase, resetAfter]);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      // Nothing gets out, and nothing else gets in.
      if (disabled || phase !== "idle") return;
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (event.defaultPrevented) return;
      onSwallow?.();

      const hole = holeRef.current?.getBoundingClientRect();
      const box = event.currentTarget.getBoundingClientRect();
      const zoom = box.width / event.currentTarget.offsetWidth || 1;
      if (hole && wordRef.current) {
        setDrops(
          Array.from(wordRef.current.children, (letter) => {
            const at = letter.getBoundingClientRect();
            return (hole.left + hole.width / 2 - at.left - at.width / 2) / zoom;
          }),
        );
      }
      setPhase(reduceMotion ? "gone" : "falling");
    };

    const falling = phase === "falling";
    const step = (FALL_MS - 300) / 1000 / Math.max(1, letters.length - 1);

    return (
      <MotionConfig reducedMotion="user">
        <Button
          ref={ref}
          type={type}
          disabled={disabled}
          aria-disabled={phase !== "idle" || undefined}
          data-phase={phase}
          onClick={handleClick}
          className={cn(
            "group/hole relative isolate inline-flex h-9 cursor-pointer items-center justify-center gap-2.5 rounded-[10px] pr-4 pl-3 text-sm font-medium whitespace-nowrap text-neutral-50 outline-none select-none dark:text-neutral-900",
            "transition-[scale] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)]",
            "active:scale-[0.97] active:duration-100 active:ease-out motion-reduce:active:scale-100",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
            className,
          )}
          {...props}
        >
          {/* The button's own body goes in last, and comes back with a bang. */}
          <motion.span
            aria-hidden
            className={cn(
              "absolute inset-0 -z-10 rounded-[inherit]",
              // Dark graded surface on light pages, light on dark ones, with one hairline.
              "bg-linear-to-b from-[#353535] to-[#272727] text-neutral-50 shadow-[0_0_0_1px_rgb(0_0_0/0.9)] dark:from-white dark:to-neutral-200 dark:text-neutral-900 dark:shadow-[0_0_0_1px_rgb(255_255_255/0.9)]",
            )}
            style={{ originX: "21px", originY: "50%" }}
            initial={false}
            animate={
              falling
                ? { scaleX: [1, 1, 1.02, 0], scaleY: [1, 1, 0.9, 0], rotate: [0, 0, 0, -8] }
                : { scaleX: 1, scaleY: 1, rotate: 0 }
            }
            transition={
              falling
                ? { duration: TOTAL, times: [0, FALL_MS / 1000 / TOTAL, 0.68, 0.92], ease: "easeIn" }
                : { type: "spring", stiffness: 520, damping: 24 }
            }
          />

          <motion.span
            ref={holeRef}
            aria-hidden
            className="relative size-4.5 flex-none"
            initial={false}
            animate={falling ? { scale: [1, 1.25, 1.5, 1.7, 0.5] } : { scale: 1 }}
            transition={
              falling
                ? { duration: TOTAL, times: [0, 0.2, 0.55, 0.85, 1], ease: "easeInOut" }
                : { type: "spring", stiffness: 520, damping: 18 }
            }
          >
            {phase === "gone" && !reduceMotion ? (
              <motion.span
                className="absolute -inset-1 rounded-full border-2 border-[#ffb35c]"
                initial={{ scale: 0.4, opacity: 1 }}
                animate={{ scale: 3.4, opacity: 0 }}
                transition={{ duration: 0.5, ease: "easeOut" }}
              />
            ) : null}
            {/* Hot gas around the edge. It spins up under the cursor. */}
            <span
              className={cn(
                "absolute inset-0 rounded-full bg-[conic-gradient(#ff7a18,#ffd9a0_25%,#ff7a18_45%,#7a2a00_70%,#ff7a18)] transition-[rotate] duration-700 ease-out motion-safe:group-hover/hole:rotate-360",
                falling && "rotate-[1080deg] duration-1100 ease-in",
              )}
            />
            <span className="absolute inset-0.75 rounded-full bg-black shadow-[0_0_3px_1px_#000]" />
          </motion.span>

          {/* Both labels share one cell, so the width never changes. */}
          <span className="grid text-left">
            <span className="sr-only">{phase === "gone" ? goneLabel : label}</span>
            <span ref={wordRef} aria-hidden className="inline-flex [grid-area:1/1]">
              {letters.map((letter, i) => (
                <motion.span
                  key={i}
                  className="inline-block whitespace-pre"
                  initial={false}
                  animate={
                    falling
                      ? {
                          x: [0, (drops[i] ?? 0) * 0.12, drops[i] ?? 0],
                          scaleX: [1, 2.1, 0.2],
                          scaleY: [1, 0.55, 0.1],
                          opacity: [1, 1, 0],
                        }
                      : { x: 0, scaleX: 1, scaleY: 1, opacity: phase === "idle" ? 1 : 0 }
                  }
                  transition={
                    falling
                      ? { duration: 0.3, delay: i * step, times: [0, 0.45, 1], ease: "easeIn" }
                      : { duration: 0, opacity: { duration: phase === "idle" ? 0.25 : 0 } }
                  }
                >
                  {letter}
                </motion.span>
              ))}
            </span>
            <motion.span
              aria-hidden
              className="[grid-area:1/1]"
              initial={false}
              animate={{ opacity: phase === "gone" ? 1 : 0 }}
              transition={{ duration: 0.18, delay: phase === "gone" ? 0.12 : 0 }}
            >
              {goneLabel}
            </motion.span>
          </span>
        </Button>
      </MotionConfig>
    );
  },
);

BlackHoleButton.displayName = "BlackHoleButton";

export default BlackHoleButton;
