"use client";

import * as React from "react";
import { motion, MotionConfig, useReducedMotion } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface AddToCartButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  /** Label used when no children are provided. */
  label?: React.ReactNode;
  /** Label shown once the cart has left. */
  addedLabel?: React.ReactNode;
  /** Milliseconds before the button is ready again. */
  resetAfter?: number;
  /** Fired on click, before the cart rolls in. */
  onAdd?: () => void;
}

type Phase = "idle" | "riding" | "added";

/** One trip: roll in, take the box, leave on two wheels. */
const RIDE_MS = 1500;
const TRIP = { duration: RIDE_MS / 1000 };

function Cart() {
  return (
    <motion.span
      className="absolute inset-0 flex items-center justify-center"
      initial={{ x: "-72%" }}
      animate={{ x: ["-72%", "0%", "0%", "-5%", "72%"] }}
      transition={{ ...TRIP, times: [0, 0.32, 0.62, 0.7, 1], ease: ["easeOut", "linear", "easeOut", "easeIn"] }}
    >
      <motion.span
        className="relative size-6"
        style={{ originX: 0.35, originY: 0.95 }}
        initial={{ rotate: 0 }}
        animate={{ rotate: [0, 0, 9, 0, 0, 5, 0, 0, -24, -18] }}
        transition={{ ...TRIP, times: [0, 0.26, 0.33, 0.4, 0.52, 0.55, 0.6, 0.68, 0.78, 1] }}
      >
        {/* The box falls behind the basket, then rides along in it. */}
        <motion.span
          className="absolute top-0 left-[9px] size-2.5 rounded-[2px] bg-[#a3683a] shadow-[inset_0_0_0_1px_rgb(0_0_0/0.25)]"
          initial={{ y: -30, rotate: -30 }}
          animate={{ y: [-30, -30, 1, -4, 1], rotate: [-30, -30, 0, 7, 4] }}
          transition={{ ...TRIP, times: [0, 0.36, 0.52, 0.57, 0.62], ease: ["linear", "easeIn", "easeOut", "easeIn"] }}
        >
          <span className="absolute inset-x-1 top-0 h-full bg-[#e2b07e]" />
        </motion.span>
        {/* Cart from Lucide, ISC License. */}
        <svg
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth={2}
          strokeLinecap="round"
          strokeLinejoin="round"
          className="absolute inset-0 size-full overflow-visible"
        >
          <path d="M2.05 2.05h2l2.66 12.42a2 2 0 0 0 2 1.58h9.78a2 2 0 0 0 1.95-1.57l1.65-7.43H5.12" />
          <circle cx="8" cy="20.5" r="1.4" />
          {/* Every cart has one bad wheel. */}
          <motion.circle
            cx="18.5"
            cy="20.5"
            r="1.4"
            initial={{ x: 0 }}
            animate={{ x: [0, 1.6, -1.6, 1.6, -1.6, 0] }}
            transition={{ duration: 0.24, repeat: Infinity }}
          />
        </svg>
      </motion.span>
    </motion.span>
  );
}

export const AddToCartButton = React.forwardRef<HTMLButtonElement, AddToCartButtonProps>(
  (
    {
      children,
      label = "Add to cart",
      addedLabel = "Added",
      resetAfter = 1600,
      onAdd,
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
        () => setPhase(phase === "riding" ? "added" : "idle"),
        phase === "riding" ? RIDE_MS : resetAfter,
      );
      return () => window.clearTimeout(timer);
    }, [phase, resetAfter]);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      // One box per trip.
      if (disabled || phase === "riding") return;
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (event.defaultPrevented) return;
      onAdd?.();
      setPhase(reduceMotion ? "added" : "riding");
    };

    return (
      <MotionConfig reducedMotion="user">
        <Button
          ref={ref}
          type={type}
          disabled={disabled}
          aria-busy={phase === "riding" || undefined}
          data-phase={phase}
          onClick={handleClick}
          className={cn(
            "relative inline-flex h-9 cursor-pointer items-center justify-center overflow-hidden rounded-full px-5 text-sm font-medium whitespace-nowrap outline-none select-none",
            "bg-[#ffd814] text-neutral-950 hover:bg-[#f7ca00]",
            "transition-[background-color,scale] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)]",
            "active:scale-[0.97] active:duration-100 active:ease-out motion-reduce:active:scale-100",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
            className,
          )}
          {...props}
        >
          {/* Both labels share one cell, so the width never changes. */}
          <span className="grid place-items-center">
            <motion.span
              aria-hidden={phase === "added"}
              className="[grid-area:1/1]"
              initial={false}
              animate={phase === "idle" ? { opacity: 1, y: 0 } : { opacity: 0, y: -10 }}
              transition={{ duration: 0.18, ease: "easeOut" }}
            >
              {children ?? label}
            </motion.span>
            <motion.span
              aria-hidden={phase !== "added"}
              className="inline-flex items-center gap-1.5 [grid-area:1/1]"
              initial={false}
              animate={phase === "added" ? { opacity: 1, y: 0 } : { opacity: 0, y: 10 }}
              transition={{ duration: 0.2, ease: "easeOut" }}
            >
              <svg
                aria-hidden
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth={2.6}
                strokeLinecap="round"
                strokeLinejoin="round"
                className="size-4"
              >
                <motion.path
                  d="M20 6 9 17l-5-5"
                  initial={false}
                  animate={{ pathLength: phase === "added" ? 1 : 0 }}
                  transition={{ duration: phase === "added" ? 0.28 : 0, ease: "easeOut", delay: phase === "added" ? 0.08 : 0 }}
                />
              </svg>
              {addedLabel}
            </motion.span>
          </span>

          {phase === "riding" ? (
            <span aria-hidden className="pointer-events-none absolute inset-0">
              <Cart />
            </span>
          ) : null}
          <span role="status" className="sr-only">
            {phase === "added" ? addedLabel : ""}
          </span>
        </Button>
      </MotionConfig>
    );
  },
);

AddToCartButton.displayName = "AddToCartButton";

export default AddToCartButton;
