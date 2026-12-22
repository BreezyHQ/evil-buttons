"use client";

import * as React from "react";
import { animate, motion, MotionConfig, useMotionValue, useReducedMotion } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface SkipAdButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  /** Seconds to wait before each ad can be skipped. */
  seconds?: number;
  /** How many ads there really are. Every skip but the last one starts another. */
  ads?: number;
  /** Label once the ad can be skipped. */
  label?: React.ReactNode;
  /** Label in front of the countdown. */
  waitLabel?: React.ReactNode;
  /** Label shown when there is another ad. */
  moreLabel?: React.ReactNode;
  /** Label once the last ad is gone. */
  skippedLabel?: React.ReactNode;
  /** Milliseconds before it starts over. Leave it out to stay on `skippedLabel`. */
  resetAfter?: number;
  /** Fired when the last ad is skipped. */
  onSkip?: () => void;
}

type Phase = "waiting" | "ready" | "more" | "skipped";

/** How long the bad news stays up. */
const MORE_MS = 1100;

export const SkipAdButton = React.forwardRef<HTMLButtonElement, SkipAdButtonProps>(
  (
    {
      children,
      seconds = 5,
      ads = 2,
      label = "Skip ad",
      waitLabel = "Skip in",
      moreLabel = "One more ad",
      skippedLabel = "Skipped",
      resetAfter,
      onSkip,
      onClick,
      className,
      disabled,
      type = "button",
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion() ?? false;
    const [state, setState] = React.useState<{ phase: Phase; ad: number; left: number }>({
      phase: "waiting",
      ad: 1,
      left: seconds,
    });
    const { phase, ad, left } = state;
    const shake = useMotionValue(0);

    React.useEffect(() => {
      const next = {
        waiting: {
          after: 1000,
          state: { ad, left: left - 1, phase: left <= 1 ? ("ready" as const) : ("waiting" as const) },
        },
        more: { after: MORE_MS, state: { ad: ad + 1, left: seconds, phase: "waiting" as const } },
        ready: null,
        skipped:
          resetAfter === undefined
            ? null
            : { after: resetAfter, state: { ad: 1, left: seconds, phase: "waiting" as const } },
      }[phase];
      if (!next) return;
      const timer = window.setTimeout(() => setState(next.state), next.after);
      return () => window.clearTimeout(timer);
    }, [ad, left, phase, resetAfter, seconds]);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (disabled || event.defaultPrevented) return;
      if (phase === "waiting" && !reduceMotion) {
        animate(shake, [0, -5, 5, -3, 3, 0], { duration: 0.32 });
      }
      if (phase !== "ready") return;
      if (ad < ads) {
        setState({ ad, left: seconds, phase: "more" });
      } else {
        setState({ ad, left: 0, phase: "skipped" });
        onSkip?.();
      }
    };

    const labels: Record<Phase, React.ReactNode> = {
      waiting: (
        <>
          {waitLabel} <span className="inline-block min-w-[1ch] tabular-nums">{Math.max(1, left)}</span>
        </>
      ),
      ready: children ?? label,
      more: moreLabel,
      skipped: skippedLabel,
    };

    return (
      <MotionConfig reducedMotion="user">
        <Button
          ref={ref}
          type={type}
          disabled={disabled}
          aria-disabled={phase !== "ready" || undefined}
          data-phase={phase}
          onClick={handleClick}
          className={cn(
            "inline-flex h-9 cursor-pointer rounded-full text-sm font-medium whitespace-nowrap outline-none select-none",
            "transition-[scale] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)] active:scale-[0.97] active:duration-100 active:ease-out motion-reduce:active:scale-100",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
            phase === "waiting" && "cursor-not-allowed",
            className,
          )}
          {...props}
        >
          <motion.span
            className="relative inline-flex h-full w-full items-center justify-center gap-2 overflow-hidden rounded-full bg-neutral-950 px-4 text-neutral-50 dark:bg-neutral-50 dark:text-neutral-950"
            style={{ x: shake }}
          >
            {/* Every label shares one cell, so the width never changes. */}
            <span className="grid place-items-center">
              {(Object.keys(labels) as Phase[]).map((key) => (
                <motion.span
                  key={key}
                  aria-hidden={phase !== key}
                  className="[grid-area:1/1]"
                  initial={false}
                  animate={
                    phase === key
                      ? // Without the icon beside it, the last label moves to the middle.
                        { opacity: key === "waiting" ? 0.72 : 1, y: 0, x: key === "skipped" ? 12 : 0 }
                      : { opacity: 0, y: 8, x: 0 }
                  }
                  transition={{ duration: phase === key ? 0.2 : 0.1, ease: "easeOut" }}
                >
                  {labels[key]}
                </motion.span>
              ))}
            </span>
            <motion.svg
              aria-hidden
              viewBox="0 0 24 24"
              fill="currentColor"
              className="size-4 flex-none"
              initial={false}
              animate={
                phase === "skipped"
                  ? { x: [0, -5, 48], opacity: 1 }
                  : { x: 0, opacity: phase === "ready" ? 1 : 0.35 }
              }
              transition={
                phase === "skipped"
                  ? { duration: 0.42, times: [0, 0.3, 1], ease: ["easeOut", "easeIn"] }
                  : { duration: 0.2 }
              }
            >
              <path d="M5 5.3v13.4c0 .9 1 1.4 1.7.9l9.3-6.7c.6-.4.6-1.4 0-1.8L6.7 4.4C6 3.9 5 4.4 5 5.3Z" />
              <rect x="17.6" y="4.2" width="2.6" height="15.6" rx="1.2" />
            </motion.svg>

            {/* The yellow ad bar. It fills up, then starts all over again. */}
            {phase === "waiting" || phase === "ready" ? (
              <motion.span
                key={ad}
                aria-hidden
                className="absolute inset-x-0 bottom-0 h-0.75 origin-left bg-[#ffcc00]"
                initial={{ scaleX: 0 }}
                animate={{ scaleX: 1 }}
                transition={{ duration: seconds, ease: "linear" }}
              />
            ) : null}
          </motion.span>
        </Button>
      </MotionConfig>
    );
  },
);

SkipAdButton.displayName = "SkipAdButton";

export default SkipAdButton;
