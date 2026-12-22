"use client";

import * as React from "react";
import { motion, MotionConfig, useReducedMotion } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface CookieButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  /** Label used when no children are provided. */
  label?: React.ReactNode;
  /** Label once the cookie is gone. */
  acceptedLabel?: React.ReactNode;
  /** Milliseconds before a fresh cookie appears. Leave it out to stay on `acceptedLabel`. */
  resetAfter?: number;
  /** Fired on click, at the first bite. */
  onAccept?: () => void;
}

type Phase = "idle" | "eating" | "watching";

/** Bites two and three follow the first on their own. */
const BITES = [
  { at: 0.02, holes: [[21, 4, 6.2], [15.5, 2, 3.4], [22.5, 10.5, 3.2]] },
  { at: 0.32, holes: [[3, 19, 7], [9.5, 22, 4], [1.5, 11.5, 3.6]] },
  { at: 0.62, holes: [[14, 15, 9], [8, 6, 8], [19, 17, 8]] },
];
const EAT_MS = 900;

const CHIPS = [[8.2, 8.4, 1.5], [14.6, 9.6, 1.3], [10.4, 14.2, 1.6], [16.2, 15.2, 1.4], [6.6, 13, 1]];

function Cookie({ eating }: { eating: boolean }) {
  const id = React.useId();
  return (
    <motion.svg
      viewBox="0 0 24 24"
      className="absolute inset-0 size-full overflow-visible"
      initial={false}
      animate={
        eating
          ? { rotate: [0, -16, 0, 0, 18, 0, 0, -12, 0], scale: [1, 0.88, 1, 1, 0.88, 1, 1, 0.8, 0.8] }
          : { rotate: 0, scale: 1 }
      }
      transition={
        eating
          ? { duration: 0.84, times: [0, 0.07, 0.2, 0.36, 0.43, 0.56, 0.72, 0.8, 1] }
          : { duration: 0 }
      }
    >
      <mask id={id} maskUnits="userSpaceOnUse" x="-2" y="-2" width="28" height="28">
        <rect x="-2" y="-2" width="28" height="28" fill="#fff" />
        {BITES.map(({ at, holes }) =>
          holes.map(([cx, cy, r]) => (
            <motion.circle
              key={`${cx} ${cy}`}
              cx={cx}
              cy={cy}
              r={r}
              fill="#000"
              initial={false}
              animate={{ opacity: eating ? 1 : 0 }}
              transition={{ duration: 0.01, delay: eating ? at + 0.05 : 0 }}
            />
          )),
        )}
      </mask>
      <g mask={`url(#${id})`}>
        <circle cx="12" cy="12" r="10" fill="#d29a5c" stroke="#a96f35" strokeWidth="1.4" />
        {CHIPS.map(([cx, cy, r]) => (
          <circle key={cx} cx={cx} cy={cy} r={r} fill="#5b3217" />
        ))}
      </g>
    </motion.svg>
  );
}

/** The thing that was behind the cookie all along. */
function Eye() {
  return (
    <motion.svg
      viewBox="0 0 24 24"
      className="absolute inset-0 size-full overflow-visible"
      initial={{ scaleY: 0 }}
      animate={{ scaleY: [0, 1, 1, 0.1, 1] }}
      transition={{ duration: 1.7, times: [0, 0.12, 0.84, 0.92, 1] }}
    >
      <path
        d="M2 12c2.3-4.4 5.7-6.6 10-6.6s7.7 2.2 10 6.6c-2.3 4.4-5.7 6.6-10 6.6S4.3 16.4 2 12Z"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.9"
        strokeLinejoin="round"
      />
      <motion.circle
        cx="12"
        cy="12"
        r="3.1"
        fill="#ef4444"
        initial={{ x: 0 }}
        animate={{ x: [0, 4, 4, -4, -4, 0] }}
        transition={{ duration: 1.5, delay: 0.25, times: [0, 0.15, 0.4, 0.55, 0.85, 1] }}
      />
    </motion.svg>
  );
}

export const CookieButton = React.forwardRef<HTMLButtonElement, CookieButtonProps>(
  (
    {
      children,
      label = "Accept cookies",
      acceptedLabel = "We see you now",
      resetAfter,
      onAccept,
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

    React.useEffect(() => {
      if (phase === "idle" || (phase === "watching" && resetAfter === undefined)) return;
      const timer = window.setTimeout(
        () => setPhase(phase === "eating" ? "watching" : "idle"),
        phase === "eating" ? EAT_MS : resetAfter,
      );
      return () => window.clearTimeout(timer);
    }, [phase, resetAfter]);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      // One cookie, one consent.
      if (disabled || phase !== "idle") return;
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (event.defaultPrevented) return;
      onAccept?.();
      setPhase(reduceMotion ? "watching" : "eating");
    };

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
            "group/cookie relative inline-flex h-9 cursor-pointer items-center justify-center gap-2 rounded-[10px] pr-4 pl-3 text-sm font-medium whitespace-nowrap outline-none select-none",
            // Dark graded surface on light pages, light on dark ones, with one hairline.
            "bg-linear-to-b from-[#353535] to-[#272727] text-neutral-50 shadow-[0_0_0_1px_rgb(0_0_0/0.9)] dark:from-white dark:to-neutral-200 dark:text-neutral-900 dark:shadow-[0_0_0_1px_rgb(255_255_255/0.9)]",
            "transition-[scale,filter] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)] hover:brightness-110 dark:hover:brightness-95",
            "active:scale-[0.97] active:brightness-95 active:duration-100 active:ease-out motion-reduce:active:scale-100 dark:active:brightness-90",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
            className,
          )}
          {...props}
        >
          <span
            aria-hidden
            className={cn(
              "relative size-5 flex-none transition-[rotate] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)]",
              phase === "idle" && "motion-safe:group-hover/cookie:-rotate-20",
            )}
          >
            {phase === "watching" ? <Eye /> : <Cookie eating={phase === "eating"} />}
            {phase === "eating"
              ? BITES.map(({ at }, bite) =>
                  [0, 1, 2, 3].map((i) => {
                    const side = i % 2 ? 1 : -1;
                    return (
                      <motion.span
                        key={`${bite}-${i}`}
                        className={cn(
                          "pointer-events-none absolute top-1/2 left-1/2 rounded-[1px]",
                          i > 1 ? "size-0.75 bg-[#5b3217]" : "size-1 bg-[#d29a5c]",
                        )}
                        initial={{ x: 0, y: 0, opacity: 0, rotate: 0 }}
                        animate={{
                          x: [0, side * (5 + i * 2), side * (9 + i * 3)],
                          y: [0, -8 - i, 26 + bite * 3],
                          opacity: [0, 1, 0],
                          rotate: side * 220,
                        }}
                        transition={{
                          delay: at + 0.05,
                          duration: 0.6,
                          times: [0, 0.3, 1],
                          ease: ["easeOut", "easeIn"],
                        }}
                      />
                    );
                  }),
                )
              : null}
          </span>

          {/* Both labels share one cell, so the width never changes. */}
          <span className="grid">
            {([
              [phase !== "watching", children ?? label],
              [phase === "watching", acceptedLabel],
            ] as const).map(([shown, text], i) => (
              <motion.span
                key={i}
                aria-hidden={!shown}
                className="[grid-area:1/1]"
                initial={false}
                animate={shown ? { opacity: 1, y: 0 } : { opacity: 0, y: i ? 6 : -6 }}
                transition={{ duration: 0.18, ease: "easeOut" }}
              >
                {text}
              </motion.span>
            ))}
          </span>
          <span role="status" className="sr-only">
            {phase === "watching" ? "Cookies accepted" : ""}
          </span>
        </Button>
      </MotionConfig>
    );
  },
);

CookieButton.displayName = "CookieButton";

export default CookieButton;
