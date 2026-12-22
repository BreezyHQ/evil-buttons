"use client";

import * as React from "react";
import { motion, MotionConfig, useReducedMotion } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface MimicButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  /** Label used when no children are provided. */
  label?: React.ReactNode;
  /** Label once it has eaten. */
  fedLabel?: React.ReactNode;
  /** Milliseconds before it is hungry again. */
  resetAfter?: number;
  /** Fired on click, at the first bite. */
  onBite?: () => void;
}

type Phase = "idle" | "chomping" | "fed";

const CHOMP_MS = 760;
const TEETH = Array.from({ length: 9 }, (_, i) => i);

/** Dark graded surface on light pages, light on dark ones, with one hairline. */
const FACE =
  "bg-linear-to-b from-[#353535] to-[#272727] text-neutral-50 shadow-[0_0_0_1px_rgb(0_0_0/0.9)] dark:from-white dark:to-neutral-200 dark:text-neutral-900 dark:shadow-[0_0_0_1px_rgb(255_255_255/0.9)]";

export const MimicButton = React.forwardRef<HTMLButtonElement, MimicButtonProps>(
  (
    {
      children,
      label = "Just a button",
      fedLabel = "Delicious",
      resetAfter = 1600,
      onBite,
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
      if (phase === "idle") return;
      const timer = window.setTimeout(
        () => setPhase(phase === "chomping" ? "fed" : "idle"),
        phase === "chomping" ? CHOMP_MS : resetAfter,
      );
      return () => window.clearTimeout(timer);
    }, [phase, resetAfter]);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      // Not with its mouth full.
      if (disabled || phase !== "idle") return;
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (event.defaultPrevented) return;
      onBite?.();
      setPhase(reduceMotion ? "fed" : "chomping");
    };

    /** The mouth opens with CSS on hover, and motion snaps it shut on top of that. */
    const jaw = (side: -1 | 1) => ({
      className: cn(
        "absolute inset-0 transition-[translate] motion-reduce:transition-none",
        phase === "idle" && "duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)]",
        phase === "idle" &&
          !disabled &&
          (side < 0
            ? "motion-safe:group-hover/mimic:-translate-y-1.75 motion-safe:group-focus-visible/mimic:-translate-y-1.75"
            : "motion-safe:group-hover/mimic:translate-y-1.75 motion-safe:group-focus-visible/mimic:translate-y-1.75"),
        phase === "chomping" && "duration-75",
        phase === "chomping" && (side < 0 ? "-translate-y-1.75" : "translate-y-1.75"),
        phase === "fed" && "duration-150 ease-linear",
      ),
      initial: false as const,
      animate:
        phase === "chomping"
          ? { y: [0, side * 3, side * -7, 0, side * -7, 0, side * -7] }
          : { y: 0 },
      transition:
        phase === "chomping"
          ? { duration: CHOMP_MS / 1000, times: [0, 0.14, 0.26, 0.46, 0.58, 0.78, 0.9] }
          : { duration: phase === "fed" ? 0.15 : 0, ease: "linear" as const },
    });

    const text = (
      <span className="grid h-full place-items-center">
        {([
          [phase !== "fed", children ?? label],
          [phase === "fed", fedLabel],
        ] as const).map(([shown, content], i) => (
          <span
            key={i}
            className={cn(
              "transition-opacity duration-150 [grid-area:1/1]",
              shown ? "opacity-100" : "opacity-0",
            )}
          >
            {content}
          </span>
        ))}
      </span>
    );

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
            "group/mimic relative isolate inline-flex h-9 cursor-pointer items-center justify-center rounded-[10px] px-4 text-sm font-medium whitespace-nowrap outline-none select-none",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
            // It eats the cursor too.
            phase === "chomping" && "cursor-none",
            className,
          )}
          {...props}
        >
          {/* Sets the width and names the button. The jaws draw what you see. */}
          <span className="grid opacity-0">
            <span aria-hidden={phase === "fed"} className="[grid-area:1/1]">
              {children ?? label}
            </span>
            <span aria-hidden={phase !== "fed"} className="[grid-area:1/1]">
              {fedLabel}
            </span>
          </span>

          <motion.span
            aria-hidden
            className="pointer-events-none absolute inset-0"
            initial={false}
            animate={phase === "chomping" ? { rotate: [0, -2.5, 2.5, -2, 2, 0], x: [0, -2, 2, -2, 1, 0] } : { rotate: 0, x: 0 }}
            transition={{ duration: phase === "chomping" ? CHOMP_MS / 1000 : 0 }}
          >
            {/* Eyes come up from behind the top edge. */}
            <span
              className={cn(
                "absolute top-0 left-1/2 flex -translate-x-1/2 gap-1.5 transition-[translate] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)] motion-reduce:transition-none",
                phase === "chomping"
                  ? "-translate-y-4"
                  : phase === "idle" && !disabled
                    ? "translate-y-1 motion-safe:group-hover/mimic:-translate-y-4 motion-safe:group-focus-visible/mimic:-translate-y-4"
                    : "translate-y-1",
              )}
            >
              {[0, 1].map((eye) => (
                <span
                  key={eye}
                  className="grid size-3 place-items-center rounded-full bg-[#ffd23f] shadow-[0_0_0_1.5px_#171717]"
                >
                  <span className="h-2 w-0.75 rounded-full bg-neutral-950" />
                </span>
              ))}
            </span>

            <span className="absolute inset-x-1 top-1/2 h-4 -translate-y-1/2 bg-[#5c0a12]" />
            {([-1, 1] as const).map((side) => (
              <motion.span key={side} {...jaw(side)}>
                <span
                  className={cn(
                    "absolute inset-x-1.5 flex h-1.5",
                    side < 0 ? "top-1/2" : "bottom-1/2 -scale-y-100",
                  )}
                >
                  {TEETH.map((tooth) => (
                    <span
                      key={tooth}
                      className="h-full flex-1 bg-[#f6f0df] [clip-path:polygon(4%_0,96%_0,50%_100%)]"
                    />
                  ))}
                </span>
              </motion.span>
            ))}
            {([-1, 1] as const).map((side) => (
              <motion.span key={side} {...jaw(side)}>
                <span
                  className={cn("absolute inset-0 rounded-[10px]", FACE)}
                  style={{
                    clipPath: side < 0 ? "inset(-2px -2px 50% -2px)" : "inset(calc(50% - 0.6px) -2px -2px -2px)",
                  }}
                >
                  {text}
                </span>
              </motion.span>
            ))}
          </motion.span>
        </Button>
      </MotionConfig>
    );
  },
);

MimicButton.displayName = "MimicButton";

export default MimicButton;
