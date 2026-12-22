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

export interface VoodooButtonProps
  extends Omit<React.ButtonHTMLAttributes<HTMLButtonElement>, "children"> {
  /** One label per pin. The last pin fires `onCurse`. */
  labels?: React.ReactNode[];
  /** Label once the curse is on. */
  cursedLabel?: React.ReactNode;
  /** Milliseconds before the pins fall out. */
  resetAfter?: number;
  /** Fired with the number of pins after each one that isn't the last. */
  onPin?: (pins: number) => void;
  /** Fired by the last pin. */
  onCurse?: () => void;
}

type Pin = { id: number; x: number; y: number };

const LABELS = ["Stick a pin in it", "Ow.", "Please stop."];
/** Where pins go when they come from the keyboard, as parts of the button's size. */
const SPOTS = [[0.24, 0.42], [0.74, 0.5], [0.5, 0.34], [0.12, 0.6], [0.88, 0.4]];

export const VoodooButton = React.forwardRef<HTMLButtonElement, VoodooButtonProps>(
  (
    {
      labels = LABELS,
      cursedLabel = "Cursed",
      resetAfter = 1800,
      onPin,
      onCurse,
      onClick,
      className,
      disabled,
      type = "button",
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion() ?? false;
    const [pins, setPins] = React.useState<Pin[]>([]);
    const idRef = React.useRef(0);
    const flinchX = useMotionValue(0);
    const flinchY = useMotionValue(0);
    const flinchRotate = useMotionValue(0);
    const needed = Math.max(1, labels.length);
    const cursed = pins.length >= needed;

    React.useEffect(() => {
      if (!cursed) return;
      const timer = window.setTimeout(() => setPins([]), resetAfter);
      return () => window.clearTimeout(timer);
    }, [cursed, resetAfter]);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      if (disabled || cursed) return;
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (event.defaultPrevented) return;

      const box = event.currentTarget.getBoundingClientRect();
      const spot = SPOTS[pins.length % SPOTS.length];
      // Keyboard clicks have no position, so those pins get one picked for them.
      const x = event.detail ? (event.clientX - box.left) / box.width : spot[0];
      const y = event.detail ? (event.clientY - box.top) / box.height : spot[1];
      idRef.current += 1;
      setPins([...pins, { id: idRef.current, x, y }]);

      if (pins.length + 1 >= needed) onCurse?.();
      else onPin?.(pins.length + 1);

      if (reduceMotion) return;
      // It jerks away from wherever it was stuck.
      const away = (0.5 - x) * 2;
      const strength = 1 + pins.length * 0.35;
      const shape = { duration: 0.42, times: [0, 0.18, 0.5, 1] };
      animate(flinchX, [0, away * 7 * strength, away * -2.5, 0], shape);
      animate(flinchY, [0, 3 * strength, -1.5, 0], shape);
      animate(flinchRotate, [0, away * -4 * strength, away * 2, 0], shape);
    };

    return (
      <MotionConfig reducedMotion="user">
        <Button
          ref={ref}
          type={type}
          disabled={disabled}
          aria-disabled={cursed || undefined}
          data-cursed={cursed || undefined}
          onClick={handleClick}
          className={cn(
            "group/voodoo inline-flex h-9 cursor-crosshair rounded-[10px] text-sm font-medium whitespace-nowrap outline-none select-none",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
            className,
          )}
          {...props}
        >
          <motion.span
            className={cn(
              "relative inline-flex h-full w-full items-center justify-center rounded-[10px] px-4",
              // Dark graded surface on light pages, light on dark ones, with one hairline.
              "bg-linear-to-b from-[#353535] to-[#272727] text-neutral-50 shadow-[0_0_0_1px_rgb(0_0_0/0.9)] dark:from-white dark:to-neutral-200 dark:text-neutral-900 dark:shadow-[0_0_0_1px_rgb(255_255_255/0.9)]",
            )}
            style={{ x: flinchX, y: flinchY, rotate: flinchRotate }}
          >
            <motion.span
              aria-hidden
              className="absolute inset-0 rounded-[inherit] bg-linear-to-b from-[#a3121f] to-[#6d0a14]"
              initial={false}
              animate={{ opacity: cursed ? 1 : 0 }}
              transition={{ duration: cursed ? 0.12 : 0.5, delay: cursed ? 0.08 : 0 }}
            />
            {/* Sewn shut, like the doll. */}
            <span
              aria-hidden
              className={cn(
                "absolute inset-0.75 rounded-[7px] border border-dashed transition-colors duration-300",
                cursed ? "border-white/45" : "border-current/30",
              )}
            />

            {/* Every label shares one cell, so the width never changes. */}
            <span className="relative grid place-items-center">
              {[...labels, cursedLabel].map((text, i) => {
                const shown = i === Math.min(pins.length, needed);
                return (
                  <motion.span
                    key={i}
                    aria-hidden={!shown}
                    className={cn("[grid-area:1/1]", i === needed && "text-white")}
                    initial={false}
                    animate={shown ? { opacity: 1, y: 0 } : { opacity: 0, y: 5 }}
                    transition={{ duration: shown ? 0.16 : 0.08, ease: "easeOut" }}
                  >
                    {text}
                  </motion.span>
                );
              })}
            </span>

            <AnimatePresence>
              {pins.map(({ id, x, y }) => {
                const lean = (x - 0.5) * 60;
                return (
                  <motion.span
                    key={id}
                    aria-hidden
                    className="pointer-events-none absolute"
                    style={{ left: `${x * 100}%`, top: `${y * 100}%` }}
                    exit={{ y: 46, x: (x - 0.5) * 24, opacity: 0, transition: { duration: 0.5, ease: "easeIn" } }}
                  >
                    <motion.svg
                      viewBox="0 0 12 28"
                      className="absolute bottom-0 left-0 -ml-1.5 h-7 w-3 overflow-visible"
                      style={{ originX: 0.5, originY: 1 }}
                      initial={{ y: -18, opacity: 0, rotate: lean }}
                      animate={
                        cursed
                          ? { y: 0, opacity: 1, rotate: [lean, lean + 7, lean - 7, lean + 5, lean - 5, lean] }
                          : { y: 0, opacity: 1, rotate: [lean, lean + 14, lean - 9, lean + 4, lean] }
                      }
                      transition={{
                        duration: 0.1,
                        ease: "easeIn",
                        rotate: { duration: cursed ? 0.4 : 0.5, delay: 0.08, ease: "easeOut" },
                      }}
                    >
                      <path d="M6 28V7" stroke="#171717" strokeWidth="2.6" />
                      <path d="M6 28V7" stroke="#d4d4d8" strokeWidth="1.2" />
                      <circle cx="6" cy="5" r="4.2" fill="#e11d2e" stroke="#7f0d18" strokeWidth="1" />
                      <circle cx="4.7" cy="3.7" r="1.1" fill="#fff" opacity="0.75" />
                    </motion.svg>
                  </motion.span>
                );
              })}
            </AnimatePresence>
          </motion.span>
        </Button>
      </MotionConfig>
    );
  },
);

VoodooButton.displayName = "VoodooButton";

export default VoodooButton;
