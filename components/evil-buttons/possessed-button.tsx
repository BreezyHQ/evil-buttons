"use client";

import * as React from "react";
import { motion, MotionConfig, useReducedMotion } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface PossessedButtonProps
  extends Omit<React.ButtonHTMLAttributes<HTMLButtonElement>, "children"> {
  /** The label. Plain text only, since every letter moves on its own. */
  label?: string;
  /** Milliseconds the label stays backwards after a click. */
  holdFor?: number;
}

/** The same scatter for the same letter every time, from -1 to 1. */
const scatter = (seed: number) => {
  const value = Math.sin(seed * 127.1 + 11.7) * 43758.5453;
  return (value - Math.floor(value)) * 2 - 1;
};

export const PossessedButton = React.forwardRef<HTMLButtonElement, PossessedButtonProps>(
  (
    {
      label = "Perfectly normal",
      holdFor = 1100,
      onClick,
      className,
      disabled,
      type = "button",
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion() ?? false;
    const wordRef = React.useRef<HTMLSpanElement>(null);
    const [haunted, setHaunted] = React.useState(false);
    // Where each letter goes to spell the label backwards.
    const [swaps, setSwaps] = React.useState<number[] | null>(null);
    const letters = Array.from(label);
    // One letter hangs upside down. Letters like "o" and "l" wouldn't show it.
    const flipped = letters.findIndex(
      (letter, i) => i >= letters.length / 2 - 1 && !/[\silosxzHINOSXZ0]/.test(letter),
    );

    // It wakes up when the cursor or keyboard focus gets there.
    React.useEffect(() => {
      const button = wordRef.current?.closest("button");
      if (!button) return;
      const wake = (event: Event) => {
        if ((event as PointerEvent).pointerType !== "touch") setHaunted(true);
      };
      const rest = () => setHaunted(false);
      const focus = () => {
        if (button.matches(":focus-visible")) setHaunted(true);
      };
      button.addEventListener("pointerenter", wake);
      button.addEventListener("pointerleave", rest);
      button.addEventListener("focus", focus);
      button.addEventListener("blur", rest);
      return () => {
        button.removeEventListener("pointerenter", wake);
        button.removeEventListener("pointerleave", rest);
        button.removeEventListener("focus", focus);
        button.removeEventListener("blur", rest);
      };
    }, []);

    React.useEffect(() => {
      if (!swaps) return;
      const timer = window.setTimeout(() => setSwaps(null), holdFor);
      return () => window.clearTimeout(timer);
    }, [holdFor, swaps]);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      const word = wordRef.current;
      if (disabled || event.defaultPrevented || !word) return;
      setSwaps(
        Array.from(word.children, (child) => {
          const letter = child as HTMLElement;
          return word.offsetWidth - letter.offsetLeft * 2 - letter.offsetWidth;
        }),
      );
    };

    const turned = swaps !== null;

    return (
      <MotionConfig reducedMotion="user">
        <Button
          ref={ref}
          type={type}
          disabled={disabled}
          aria-label={label}
          data-turned={turned || undefined}
          onClick={handleClick}
          className={cn(
            "relative inline-flex h-9 cursor-pointer items-center justify-center rounded-[10px] px-4 text-sm font-medium whitespace-nowrap outline-none select-none",
            // Dark graded surface on light pages, light on dark ones, with one hairline.
            "bg-linear-to-b from-[#353535] to-[#272727] text-neutral-50 shadow-[0_0_0_1px_rgb(0_0_0/0.9)] dark:from-white dark:to-neutral-200 dark:text-neutral-900 dark:shadow-[0_0_0_1px_rgb(255_255_255/0.9)]",
            "transition-[scale] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)]",
            "active:scale-[0.97] active:duration-100 active:ease-out motion-reduce:active:scale-100",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
            className,
          )}
          {...props}
        >
          <motion.span
            aria-hidden
            className="absolute inset-0 rounded-[inherit] bg-linear-to-b from-[#a3121f] to-[#4a060d]"
            initial={false}
            animate={{ opacity: turned ? 1 : 0 }}
            transition={{ duration: turned ? 0.18 : 0.45 }}
          />
          <span
            ref={wordRef}
            aria-hidden
            className={cn(
              "relative inline-flex transition-colors duration-200",
              turned && "text-white",
            )}
          >
            {letters.map((letter, i) => {
              const a = scatter(i + 1);
              const b = scatter(i + 40);
              return (
                <motion.span
                  key={i}
                  className={cn(
                    "inline-block whitespace-pre transition-[rotate] duration-500 motion-reduce:transition-none",
                    i === flipped && haunted && !turned && !reduceMotion && "rotate-180",
                  )}
                  initial={false}
                  animate={
                    turned
                      ? { x: swaps[i] ?? 0, y: [null, a * 12, 0], rotate: a > 0 ? 360 : -360 }
                      : haunted && !reduceMotion
                        ? {
                            x: 0,
                            y: [0, a * 2.6, b * 2.2, 0],
                            rotate: [0, b * 11, a * 9, 0],
                          }
                        : { x: 0, y: 0, rotate: 0 }
                  }
                  transition={
                    turned
                      ? { duration: 0.5, ease: [0.5, 0, 0.2, 1] }
                      : haunted && !reduceMotion
                        ? {
                            x: { duration: 0.35 },
                            y: { duration: 2.2 + a * 0.5, repeat: Infinity, ease: "easeInOut" },
                            rotate: { duration: 2.6 + b * 0.5, repeat: Infinity, ease: "easeInOut" },
                          }
                        : { type: "spring", stiffness: 420, damping: 22 }
                  }
                >
                  {letter}
                </motion.span>
              );
            })}
          </span>
        </Button>
      </MotionConfig>
    );
  },
);

PossessedButton.displayName = "PossessedButton";

export default PossessedButton;
