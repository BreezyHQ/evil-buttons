"use client";

import * as React from "react";
import { animate, motion, MotionConfig, useMotionValue, useReducedMotion } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface FlatlineButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  /** Label while there is a heartbeat. */
  label?: React.ReactNode;
  /** Label once it has stopped. */
  deadLabel?: React.ReactNode;
  /** Whether it has stopped (controlled). */
  dead?: boolean;
  /** Whether it starts out stopped (uncontrolled). */
  defaultDead?: boolean;
  /** Heartbeats per minute at rest. */
  bpm?: number;
  /** Fired with the next state on click. Clicking it once stopped shocks it back. */
  onDeadChange?: (dead: boolean) => void;
}

/** One heartbeat, 44 units long. */
const BEAT = "h11l2-2 2 2h3l2 3 3-13 3 15 2-5h5l2.5-2.5 2.5 2.5h6";
const TRACE = `M0 12${BEAT}${BEAT}`;
/** How much faster it beats when the cursor comes near. */
const PANIC = 2.3;

export const FlatlineButton = React.forwardRef<HTMLButtonElement, FlatlineButtonProps>(
  (
    {
      children,
      label = "Kill process",
      deadLabel = "Flatlined",
      dead: deadProp,
      defaultDead = false,
      bpm = 72,
      onDeadChange,
      onClick,
      className,
      disabled,
      type = "button",
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion() ?? false;
    const [deadState, setDeadState] = React.useState(defaultDead);
    const dead = deadProp ?? deadState;
    const traceRef = React.useRef<SVGSVGElement>(null);
    const jolt = useMotionValue(0);
    const flash = useMotionValue(0);

    // The trace scrolls on its own, and only its speed changes.
    React.useEffect(() => {
      const trace = traceRef.current;
      const button = trace?.closest("button");
      if (!trace || !button || reduceMotion || dead) return;
      const scroll = trace.animate(
        [{ transform: "translateX(0)" }, { transform: "translateX(-50%)" }],
        { duration: 60000 / Math.max(1, bpm), iterations: Infinity },
      );
      const panic = () => scroll.updatePlaybackRate(PANIC);
      const calm = () => scroll.updatePlaybackRate(1);
      if (button.matches(":hover")) panic();
      button.addEventListener("pointerenter", panic);
      button.addEventListener("pointerleave", calm);
      button.addEventListener("focus", panic);
      button.addEventListener("blur", calm);
      return () => {
        // Keeps scrolling until the flat line has taken over.
        window.setTimeout(() => scroll.cancel(), 600);
        button.removeEventListener("pointerenter", panic);
        button.removeEventListener("pointerleave", calm);
        button.removeEventListener("focus", panic);
        button.removeEventListener("blur", calm);
      };
    }, [bpm, dead, reduceMotion]);

    // The shock that brings it back.
    const previousRef = React.useRef(dead);
    React.useEffect(() => {
      if (previousRef.current === dead) return;
      previousRef.current = dead;
      if (dead || reduceMotion) return;
      const running = [
        animate(jolt, [0, -9, 3, -2, 0], { duration: 0.42, times: [0, 0.18, 0.5, 0.75, 1] }),
        animate(flash, [0, 1, 0.2, 0.7, 0], { duration: 0.36 }),
      ];
      return () => {
        running.forEach((animation) => animation.stop());
        jolt.set(0);
        flash.set(0);
      };
    }, [dead, flash, jolt, reduceMotion]);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (disabled || event.defaultPrevented) return;
      if (deadProp === undefined) setDeadState(!dead);
      onDeadChange?.(!dead);
    };

    return (
      <MotionConfig reducedMotion="user">
        <Button
          ref={ref}
          type={type}
          disabled={disabled}
          aria-pressed={dead}
          onClick={handleClick}
          className={cn(
            "inline-flex h-9 cursor-pointer rounded-[10px] text-sm font-medium whitespace-nowrap outline-none select-none",
            "transition-[scale] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)]",
            "active:scale-[0.97] active:duration-100 active:ease-out motion-reduce:active:scale-100",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
            className,
          )}
          {...props}
        >
          <motion.span
            className={cn(
              "relative inline-flex h-full w-full items-center justify-center gap-2.5 overflow-hidden rounded-[10px] pr-4 pl-2",
              // Dark graded surface on light pages, light on dark ones, with one hairline.
              "bg-linear-to-b from-[#353535] to-[#272727] text-neutral-50 shadow-[0_0_0_1px_rgb(0_0_0/0.9)] dark:from-white dark:to-neutral-200 dark:text-neutral-900 dark:shadow-[0_0_0_1px_rgb(255_255_255/0.9)]",
            )}
            style={{ y: jolt }}
          >
            {/* The monitor. A flat line slides in from the right and pushes the beat out. */}
            <span
              aria-hidden
              className="relative h-6 w-11 flex-none overflow-hidden rounded-[6px] bg-black/85 mask-[linear-gradient(90deg,rgb(0_0_0/0.55),#000_30%)]"
            >
              <motion.span
                className="absolute inset-0"
                initial={false}
                animate={dead ? { x: "-100%" } : { x: ["100%", "0%"] }}
                transition={{ duration: 0.45, ease: "linear" }}
              >
                <svg
                  ref={traceRef}
                  viewBox="0 0 88 24"
                  fill="none"
                  stroke="#4ade80"
                  strokeWidth="1.6"
                  strokeLinejoin="round"
                  className="absolute inset-y-0 left-0 h-6 w-22 max-w-none"
                >
                  <path d={TRACE} />
                </svg>
              </motion.span>
              <motion.span
                className="absolute inset-0"
                initial={false}
                animate={dead ? { x: ["100%", "0%"] } : { x: "-100%" }}
                transition={{ duration: 0.45, ease: "linear" }}
              >
                <span className="absolute inset-x-0 top-1/2 h-[1.6px] bg-[#ff4d4d]" />
              </motion.span>
            </span>

            {/* Both labels share one cell, so the width never changes. */}
            <span className="grid text-left">
              {([
                [!dead, children ?? label],
                [dead, deadLabel],
              ] as const).map(([shown, text], i) => (
                <motion.span
                  key={i}
                  aria-hidden={!shown}
                  className={cn("[grid-area:1/1]", i === 1 && "text-red-300 dark:text-red-600")}
                  initial={false}
                  animate={{ opacity: shown ? 1 : 0 }}
                  transition={{ duration: 0.2, delay: shown && i === 1 ? 0.25 : 0 }}
                >
                  {text}
                </motion.span>
              ))}
            </span>
            <motion.span
              aria-hidden
              className="pointer-events-none absolute inset-0 bg-[#e0f2ff]"
              style={{ opacity: flash }}
            />
          </motion.span>
        </Button>
      </MotionConfig>
    );
  },
);

FlatlineButton.displayName = "FlatlineButton";

export default FlatlineButton;
