"use client";

import * as React from "react";
import {
  animate,
  AnimatePresence,
  motion,
  MotionConfig,
  useMotionValue,
  useReducedMotion,
} from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface ClapButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  /** Claps before the visitor's own. */
  count?: number;
  /** Claps the visitor starts with. */
  defaultClaps?: number;
  /** Most claps one visitor can give. */
  max?: number;
  /** What the hands say once they can't go on. */
  soreLabel?: React.ReactNode;
  /** Fired with the visitor's total after every clap. */
  onClap?: (claps: number) => void;
}

// hands-clapping from Phosphor Icons, MIT License.
const HANDS =
  "M220.77,83.57,199.59,47a30.14,30.14,0,0,0-41.11-11,30.49,30.49,0,0,0-4.92,3.52L144,23a30.16,30.16,0,0,0-49.55-3.78,30.18,30.18,0,0,0-28.59.8A29.95,29.95,0,0,0,53.08,57.47,29.68,29.68,0,0,0,47.32,60a30,30,0,0,0-11,41l.3.52A30.77,30.77,0,0,0,31,104a30,30,0,0,0-11,41l35.33,61a84.48,84.48,0,0,0,115.12,30.75,83.51,83.51,0,0,0,39.27-51c.39-1.45.73-2.89,1-4.35A84.13,84.13,0,0,0,220.77,83.57ZM167.71,60.45a6,6,0,0,1,11-1.45l21.18,36.57a59.85,59.85,0,0,1,7.34,39A85.15,85.15,0,0,0,201.33,122l-33-57A5.94,5.94,0,0,1,167.71,60.45Zm-55.61-24a6,6,0,0,1,7.38-4.25,6,6,0,0,1,3.65,2.8l22.33,38.55A30.7,30.7,0,0,0,140,76a30.22,30.22,0,0,0-4.9,3.52L112.7,41A6,6,0,0,1,112.1,36.45Zm-37,8a6,6,0,0,1,7.37-4.25A6.05,6.05,0,0,1,86.09,43l3.77,6.58A29.92,29.92,0,0,0,84.34,52a30.39,30.39,0,0,0-4.88,3.5L75.68,49A5.93,5.93,0,0,1,75.08,44.45ZM158.44,216a60.37,60.37,0,0,1-82.23-22L40.88,133a6,6,0,0,1,2.2-8.2A6,6,0,0,1,51.3,127l20.29,35a12,12,0,0,0,20.85-12L57.15,89a6,6,0,0,1,10.41-6L99.42,138a12,12,0,0,0,20.85-12L94.2,81.05h0l0-.05a6,6,0,0,1,10.44-6l36.57,63A12,12,0,0,0,162,126l-12.55-21.61A6,6,0,0,1,160.21,99l20.27,35A60,60,0,0,1,158.44,216Z";
const HANDS_FILLED =
  "M188.87,65A18,18,0,0,0,157.62,83L133.36,41a18,18,0,0,0-31.22,18L96.4,49A18,18,0,0,0,65.18,67l3.34,5.77A26,26,0,0,0,39.74,111l3,5.2A26,26,0,0,0,23.5,155l35.27,61a80.14,80.14,0,0,0,149.52-39.57A71.92,71.92,0,0,0,210,101.58Zm1.2,127.56A64.12,64.12,0,0,1,72.65,208L37.38,147a10,10,0,0,1,17.34-10L75,172a8,8,0,0,0,13.87-8L53.62,103A10,10,0,0,1,71,93l31.81,55a8,8,0,0,0,13.87-8l-26-45a10,10,0,0,1,17.35-10l36.5,63a8,8,0,0,0,13.87-8l-12.6-21.75A10,10,0,0,1,163.44,109l20.22,35A63.52,63.52,0,0,1,190.07,192.57Z";

/** Hold this long to start clapping on repeat. */
const HOLD_MS = 350;
const REPEAT_MS = 120;
/** How long the bubble stays after the last clap. */
const BUBBLE_MS = 900;

export const ClapButton = React.forwardRef<HTMLButtonElement, ClapButtonProps>(
  (
    {
      count = 1312,
      defaultClaps = 0,
      max = 50,
      soreLabel = "Ow.",
      onClap,
      onClick,
      onPointerDown,
      className,
      disabled,
      type = "button",
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion() ?? false;
    const [claps, setClaps] = React.useState(defaultClaps);
    const [bubble, setBubble] = React.useState(false);
    const clapsRef = React.useRef(defaultClaps);
    const heldRef = React.useRef(false);
    const bubbleTimerRef = React.useRef<number | undefined>(undefined);
    const stopHoldRef = React.useRef<(() => void) | undefined>(undefined);
    const squash = useMotionValue(1);
    const swing = useMotionValue(0);

    React.useEffect(
      () => () => {
        window.clearTimeout(bubbleTimerRef.current);
        stopHoldRef.current?.();
      },
      [],
    );

    const clap = () => {
      setBubble(true);
      window.clearTimeout(bubbleTimerRef.current);
      bubbleTimerRef.current = window.setTimeout(() => setBubble(false), BUBBLE_MS);

      if (clapsRef.current >= max) {
        // Too sore. They only shake.
        if (!reduceMotion) animate(swing, [0, -14, 12, -8, 5, 0], { duration: 0.4 });
        return;
      }
      clapsRef.current += 1;
      setClaps(clapsRef.current);
      onClap?.(clapsRef.current);
      if (reduceMotion) return;
      // Quicker while held, so each clap finishes before the next one starts.
      const duration = heldRef.current ? REPEAT_MS / 1000 : 0.3;
      animate(squash, [1, 0.8, 1.2, 1], { duration, times: [0, 0.25, 0.6, 1] });
      animate(swing, [0, clapsRef.current % 2 ? -9 : 9, 0], { duration });
    };

    const handlePointerDown = (event: React.PointerEvent<HTMLElement>) => {
      onPointerDown?.(event as React.PointerEvent<HTMLButtonElement>);
      heldRef.current = false;
      if (disabled || event.defaultPrevented || event.button !== 0) return;
      stopHoldRef.current?.();

      let repeat: number | undefined;
      const wait = window.setTimeout(() => {
        heldRef.current = true;
        clap();
        repeat = window.setInterval(() => {
          clap();
          if (clapsRef.current >= max) window.clearInterval(repeat);
        }, REPEAT_MS);
      }, HOLD_MS);
      const stop = () => {
        window.clearTimeout(wait);
        window.clearInterval(repeat);
        window.removeEventListener("pointerup", stop);
        window.removeEventListener("pointercancel", stop);
        window.removeEventListener("blur", stop);
      };
      window.addEventListener("pointerup", stop);
      window.addEventListener("pointercancel", stop);
      window.addEventListener("blur", stop);
      stopHoldRef.current = stop;
    };

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (disabled || event.defaultPrevented) return;
      // The click that ends a hold isn't another clap. Keyboard clicks have no detail.
      if (heldRef.current && event.detail > 0) return;
      clap();
    };

    const sore = claps >= max;
    const total = count + claps;
    const reserve = (count + max).toLocaleString("en-US").length;

    return (
      <MotionConfig reducedMotion="user">
        <Button
          ref={ref}
          type={type}
          disabled={disabled}
          aria-label={`Clap, ${total.toLocaleString("en-US")} claps`}
          onPointerDown={handlePointerDown}
          onClick={handleClick}
          className={cn(
            "group/clap inline-flex h-9 cursor-pointer touch-manipulation items-center justify-center gap-0.5 rounded-full pr-2.5 text-sm font-medium outline-none select-none [-webkit-touch-callout:none]",
            "text-neutral-600 transition-colors duration-200 hover:text-neutral-950 dark:text-neutral-400 dark:hover:text-neutral-50",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
            className,
          )}
          {...props}
        >
          <span
            aria-hidden
            className="relative grid size-9 flex-none place-items-center rounded-full transition-colors duration-200 group-hover/clap:bg-black/6 dark:group-hover/clap:bg-white/10"
          >
            {/* The hands get redder with every clap. */}
            <motion.svg
              viewBox="0 0 256 256"
              fill="currentColor"
              className="size-5.5 overflow-visible"
              style={{ scale: squash, rotate: swing }}
            >
              <path d={claps ? HANDS_FILLED : HANDS} />
              <path
                d={HANDS_FILLED}
                className="fill-red-500 transition-opacity duration-200"
                style={{ opacity: Math.min(1, claps / max) }}
              />
            </motion.svg>

            {claps > defaultClaps && !reduceMotion ? (
              <span key={claps} className="pointer-events-none absolute top-1/2 left-1/2">
                {[-150, -118, -90, -62, -30].map((angle, i) => (
                  <span key={angle} className="absolute" style={{ rotate: `${angle}deg` }}>
                    <motion.span
                      className="absolute -top-px h-0.5 w-1.25 rounded-full bg-current"
                      initial={{ x: 12, scaleX: 0, opacity: 1 }}
                      animate={{ x: [12, i % 2 ? 20 : 17], scaleX: [0, 1.2, 0], opacity: [1, 1, 0] }}
                      transition={{ duration: 0.32, delay: 0.06, ease: "easeOut" }}
                    />
                  </span>
                ))}
              </span>
            ) : null}

            <AnimatePresence>
              {bubble ? (
                <motion.span
                  className={cn(
                    "pointer-events-none absolute bottom-full left-1/2 mb-2 grid h-7 min-w-7 -translate-x-1/2 place-items-center rounded-full px-2 text-xs font-semibold tabular-nums",
                    sore ? "bg-red-600 text-white" : "bg-foreground text-background",
                  )}
                  initial={{ opacity: 0, y: 10, scale: 0.6 }}
                  animate={{ opacity: 1, y: 0, scale: 1 }}
                  exit={{ opacity: 0, y: -14 }}
                  transition={{ type: "spring", stiffness: 520, damping: 26, opacity: { duration: 0.14 } }}
                >
                  {sore ? soreLabel : `+${claps}`}
                </motion.span>
              ) : null}
            </AnimatePresence>
          </span>
          <span
            aria-hidden
            className="inline-flex justify-center tabular-nums"
            style={{ minWidth: `${reserve}ch` }}
          >
            {total.toLocaleString("en-US")}
          </span>
        </Button>
      </MotionConfig>
    );
  },
);

ClapButton.displayName = "ClapButton";

export default ClapButton;
