"use client";

import * as React from "react";
import {
  animate,
  motion,
  useMotionTemplate,
  useMotionValue,
  useReducedMotion,
  useSpring,
  useTransform,
} from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface HoloButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  /** Label used when no children are provided. */
  label?: React.ReactNode;
  /** How far the foil tilts towards the cursor, in degrees. */
  tilt?: number;
}

const RAINBOW =
  "linear-gradient(90deg, #ff4d8d 0%, #ffb84d 13%, #e8ff5e 26%, #4dffa6 40%, #4dd8ff 55%, #7a6bff 70%, #ff5ee6 86%, #ff4d8d 100%)";
/** Fine ruled lines, the thing that splits the light on real foil. */
const GRATING =
  "repeating-linear-gradient(58deg, rgb(255 255 255 / 0.22) 0 0.75px, transparent 0.75px 2.5px), repeating-linear-gradient(-58deg, rgb(0 0 0 / 0.16) 0 0.75px, transparent 0.75px 3px)";
const SPRING = { stiffness: 220, damping: 24 };
const SPARKLES = [
  [12, 24, 9], [30, 78, 6], [47, 16, 7], [66, 82, 9], [82, 26, 6], [93, 66, 8],
];

export const HoloButton = React.forwardRef<HTMLButtonElement, HoloButtonProps>(
  (
    {
      children,
      label = "Authentic",
      tilt = 14,
      onClick,
      className,
      disabled,
      type = "button",
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion() ?? false;
    const foilRef = React.useRef<HTMLSpanElement>(null);
    const [flashes, setFlashes] = React.useState(0);
    // Where the light is, from 0 to 1 across the foil.
    const lightX = useSpring(0.3, SPRING);
    const lightY = useSpring(0.35, SPRING);
    const sweep = useMotionValue(0);
    // It lies flat until the cursor leans on it.
    const rotateX = useSpring(0, SPRING);
    const rotateY = useSpring(0, SPRING);
    const hue = useTransform(() => (lightX.get() * 0.8 + lightY.get() * 0.35 + sweep.get()) * 100);
    const glareX = useTransform(lightX, (x) => x * 100);
    const glareY = useTransform(lightY, (y) => y * 100);
    const rainbowAt = useMotionTemplate`${hue}% 50%`;
    const glare = useMotionTemplate`radial-gradient(60px 44px at ${glareX}% ${glareY}%, rgb(255 255 255 / 0.75), rgb(255 255 255 / 0.18) 55%, transparent)`;

    React.useEffect(() => {
      const button = foilRef.current?.closest("button");
      if (!button) return;
      const move = (event: PointerEvent) => {
        if (event.pointerType === "touch") return;
        const box = button.getBoundingClientRect();
        const x = (event.clientX - box.left) / box.width;
        const y = (event.clientY - box.top) / box.height;
        lightX.set(x);
        lightY.set(y);
        if (reduceMotion) return;
        rotateX.set((0.5 - y) * tilt);
        rotateY.set((x - 0.5) * tilt);
      };
      const leave = () => {
        lightX.set(0.3);
        lightY.set(0.35);
        rotateX.set(0);
        rotateY.set(0);
      };
      button.addEventListener("pointermove", move);
      button.addEventListener("pointerleave", leave);
      return () => {
        button.removeEventListener("pointermove", move);
        button.removeEventListener("pointerleave", leave);
      };
    }, [lightX, lightY, reduceMotion, rotateX, rotateY, tilt]);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (disabled || event.defaultPrevented || reduceMotion) return;
      setFlashes(flashes + 1);
      // At three times the width, 150% is one full trip, so it ends where it started.
      animate(sweep, [0, 1.5], { duration: 0.9, ease: [0.2, 0.7, 0.2, 1], onComplete: () => sweep.set(0) });
    };

    return (
      <Button
        ref={ref}
        type={type}
        disabled={disabled}
        onClick={handleClick}
        className={cn(
          "inline-flex h-10 cursor-pointer rounded-[9px] text-sm font-semibold whitespace-nowrap outline-none select-none",
          "transition-[scale] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)] active:scale-[0.96] active:duration-100 motion-reduce:active:scale-100",
          "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
          className,
        )}
        {...props}
      >
        <motion.span
          ref={foilRef}
          className="relative isolate inline-flex h-full w-full items-center justify-center overflow-hidden rounded-[9px] px-6 text-white dark:text-neutral-950"
          style={{ rotateX, rotateY, transformPerspective: 420 }}
        >
          {/* Black foil on light pages, silver on dark ones. */}
          <span
            aria-hidden
            className="absolute inset-0 -z-10 bg-[linear-gradient(120deg,#15151b,#2c2c38_38%,#17171e_62%,#33333f)] dark:bg-[linear-gradient(120deg,#f7f7fa,#c9ccd6_38%,#ffffff_62%,#d5d8e0)]"
          />
          <motion.span
            aria-hidden
            className="absolute inset-y-0 -inset-x-5 -z-10 -skew-x-24 bg-size-[300%_100%] opacity-70 mix-blend-color-dodge dark:opacity-60 dark:mix-blend-multiply"
            style={{ backgroundImage: RAINBOW, backgroundPosition: rainbowAt }}
          />
          <span aria-hidden className="absolute inset-0 -z-10 mix-blend-overlay" style={{ backgroundImage: GRATING }} />
          <motion.span
            aria-hidden
            className="absolute inset-0 -z-10 mix-blend-overlay"
            style={{ backgroundImage: glare }}
          />
          <span
            aria-hidden
            className="absolute inset-0 rounded-[inherit] shadow-[inset_0_0_0_1px_rgb(255_255_255/0.28)] dark:shadow-[inset_0_0_0_1px_rgb(255_255_255/0.8)]"
          />
          {flashes
            ? SPARKLES.map(([left, top, size], i) => (
                <motion.svg
                  key={`${flashes}-${i}`}
                  aria-hidden
                  viewBox="0 0 10 10"
                  className="pointer-events-none absolute fill-white"
                  style={{ left: `${left}%`, top: `${top}%`, width: size, height: size, margin: size / -2 }}
                  initial={{ scale: 0, rotate: 0 }}
                  animate={{ scale: [0, 1.3, 0], rotate: 90 }}
                  transition={{ duration: 0.5, delay: 0.05 + left * 0.004 }}
                >
                  <path d="M5 0c.4 3 1.9 4.6 5 5-3.1.4-4.6 2-5 5-.4-3-1.9-4.6-5-5 3.1-.4 4.6-2 5-5Z" />
                </motion.svg>
              ))
            : null}
          <span className="[text-shadow:0_1px_2px_rgb(0_0_0/0.55)] dark:[text-shadow:0_1px_0_rgb(255_255_255/0.7)]">
            {children ?? label}
          </span>
        </motion.span>
      </Button>
    );
  },
);

HoloButton.displayName = "HoloButton";

export default HoloButton;
