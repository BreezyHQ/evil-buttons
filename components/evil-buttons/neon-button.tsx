"use client";

import * as React from "react";
import { motion, useReducedMotion } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface NeonButtonProps
  extends Omit<React.ButtonHTMLAttributes<HTMLButtonElement>, "children"> {
  /** The sign. Plain text only, since every letter is its own tube. */
  label?: string;
  /** Color of the gas. */
  color?: string;
  /** Positions of the letters that die on hover, counted from 0. */
  dead?: number[];
}

/** With its last letter out, the default sign says something else. */
const DEAD = [4];
const SURGE_MS = 950;

/** The same scatter for the same letter every time, from 0 to 1. */
const scatter = (seed: number) => {
  const value = Math.sin(seed * 127.1 + 11.7) * 43758.5453;
  return value - Math.floor(value);
};

export const NeonButton = React.forwardRef<HTMLButtonElement, NeonButtonProps>(
  (
    {
      label = "HELLO",
      color = "#ff2d55",
      dead = DEAD,
      onClick,
      className,
      style,
      disabled,
      type = "button",
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion() ?? false;
    const wordRef = React.useRef<HTMLSpanElement>(null);
    const [near, setNear] = React.useState(false);
    // Goes up with every click, and back to null once the power is stable again.
    const [surge, setSurge] = React.useState<number | null>(null);
    const letters = Array.from(label);

    React.useEffect(() => {
      const button = wordRef.current?.closest("button");
      if (!button) return;
      const enter = () => setNear(true);
      const leave = () => setNear(false);
      button.addEventListener("pointerenter", enter);
      button.addEventListener("pointerleave", leave);
      button.addEventListener("focus", enter);
      button.addEventListener("blur", leave);
      return () => {
        button.removeEventListener("pointerenter", enter);
        button.removeEventListener("pointerleave", leave);
        button.removeEventListener("focus", enter);
        button.removeEventListener("blur", leave);
      };
    }, []);

    React.useEffect(() => {
      if (surge === null) return;
      const timer = window.setTimeout(() => setSurge(null), SURGE_MS);
      return () => window.clearTimeout(timer);
    }, [surge]);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (disabled || event.defaultPrevented || reduceMotion) return;
      setSurge((count) => (count ?? 0) + 1);
    };

    const surging = surge !== null;
    /** Tubes don't fade. They strike, fail and strike again. */
    const strike = (seed: number) => {
      const late = 0.3 + scatter(seed) * 0.35;
      return {
        animate: { opacity: [1, 0, 0, 1, 0.15, 0.9, 0.2, 1] },
        transition: {
          duration: SURGE_MS / 1000,
          times: [0, 0.03, late, late + 0.04, late + 0.08, late + 0.16, late + 0.2, late + 0.27],
          ease: "linear" as const,
        },
      };
    };
    const steady = { animate: { opacity: disabled ? 0 : 1 }, transition: { duration: 0.08 } };

    return (
      <Button
        ref={ref}
        type={type}
        disabled={disabled}
        aria-label={label}
        onClick={handleClick}
        style={{ "--neon": color, ...style } as React.CSSProperties}
        className={cn(
          "group/neon relative isolate inline-flex h-11 cursor-pointer items-center justify-center rounded-[12px] px-6 whitespace-nowrap outline-none select-none",
          "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
          className,
        )}
        {...props}
      >
        {/* Light on the wall behind the sign. */}
        <motion.span
          key={`wall-${surge ?? 0}`}
          aria-hidden
          className="pointer-events-none absolute -inset-3 -z-20 rounded-[28px] bg-(--neon) blur-xl"
          initial={false}
          {...(surging
            ? {
                animate: { opacity: [0.3, 0, 0, 0.34, 0.06, 0.3] },
                transition: { duration: SURGE_MS / 1000, times: [0, 0.03, 0.45, 0.5, 0.6, 0.9] },
              }
            : { animate: { opacity: disabled ? 0 : near ? 0.42 : 0.3 }, transition: { duration: 0.15 } })}
        />
        <span aria-hidden className="absolute inset-0 -z-10 rounded-[inherit] bg-[#0d0b11] shadow-[inset_0_0_0_1px_rgb(255_255_255/0.08)]" />

        {/* The tube around the sign: cold glass first, then the light in it. */}
        <span
          aria-hidden
          className="absolute inset-1.25 rounded-[8px] border-2 border-[color-mix(in_oklab,var(--neon)_30%,#26222b)]"
        />
        <motion.span
          key={`tube-${surge ?? 0}`}
          aria-hidden
          className="absolute inset-1.25 rounded-[8px] border-2 border-[color-mix(in_oklab,var(--neon)_45%,white)] shadow-[0_0_6px_var(--neon),0_0_16px_var(--neon),inset_0_0_6px_var(--neon),inset_0_0_14px_color-mix(in_oklab,var(--neon)_60%,transparent)]"
          initial={false}
          {...(surging ? strike(3) : steady)}
        />

        <span
          ref={wordRef}
          aria-hidden
          className="relative inline-flex font-[ui-rounded,'Arial_Rounded_MT_Bold','Varela_Round',Nunito,sans-serif] text-[17px] leading-none tracking-[0.14em] [margin-right:-0.14em]"
        >
          {letters.map((letter, i) => {
            const dying = near && !surging && dead.includes(i);
            return (
              <span key={i} className="relative whitespace-pre">
                <span className="text-[color-mix(in_oklab,var(--neon)_30%,#2a2630)]">{letter}</span>
                <motion.span
                  key={surge ?? 0}
                  className="absolute inset-0 text-[color-mix(in_oklab,var(--neon)_22%,white)] [text-shadow:0_0_3px_var(--neon),0_0_8px_var(--neon),0_0_18px_var(--neon)]"
                  initial={false}
                  {...(surging
                    ? strike(i + 7)
                    : dying && !reduceMotion
                      ? {
                          animate: { opacity: [1, 0.2, 0.9, 0.1, 0.7, 0, 0, 0.35, 0] },
                          transition: { duration: 0.9, ease: "linear" as const },
                        }
                      : dying
                        ? { animate: { opacity: 0 }, transition: { duration: 0.2 } }
                        : steady)}
                >
                  {letter}
                </motion.span>
              </span>
            );
          })}
        </span>
      </Button>
    );
  },
);

NeonButton.displayName = "NeonButton";

export default NeonButton;
