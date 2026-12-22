"use client";

import * as React from "react";
import { motion, MotionConfig, useReducedMotion } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface SlimeButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  /** Label used when no children are provided. */
  label?: React.ReactNode;
  /** Color of the slime. */
  color?: string;
}

/** Drips along the bottom edge: position and width in %, px, and how far each one hangs. */
const DRIPS = [
  { left: 13, width: 13, hang: 9, reach: 1.9 },
  { left: 27, width: 9, hang: 4, reach: 1.5 },
  { left: 52, width: 11, hang: 6, reach: 2.3 },
  { left: 72, width: 15, hang: 13, reach: 1.6 },
  { left: 86, width: 9, hang: 3, reach: 1.7 },
];

export const SlimeButton = React.forwardRef<HTMLButtonElement, SlimeButtonProps>(
  (
    {
      children,
      label = "Touch it",
      color = "#7ed321",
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
    const filterId = `slime-${React.useId().replace(/[^a-zA-Z0-9]/g, "")}`;
    const layerRef = React.useRef<HTMLSpanElement>(null);
    const [near, setNear] = React.useState(false);
    const [squish, setSquish] = React.useState(0);

    React.useEffect(() => {
      const button = layerRef.current?.closest("button");
      if (!button) return;
      const enter = () => setNear(true);
      const leave = () => setNear(false);
      button.addEventListener("pointerenter", enter);
      button.addEventListener("pointerleave", leave);
      return () => {
        button.removeEventListener("pointerenter", enter);
        button.removeEventListener("pointerleave", leave);
      };
    }, []);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (disabled || event.defaultPrevented) return;
      setSquish(squish + 1);
    };

    const wobble =
      squish && !reduceMotion
        ? { scaleX: [1, 1.1, 0.95, 1.03, 1], scaleY: [1, 0.76, 1.1, 0.96, 1] }
        : { scaleX: 1, scaleY: 1 };
    const wobbling = { duration: 0.6, times: [0, 0.18, 0.45, 0.72, 1], ease: "easeOut" as const };

    return (
      <MotionConfig reducedMotion="user">
        <Button
          ref={ref}
          type={type}
          disabled={disabled}
          onClick={handleClick}
          style={{ "--slime": color, ...style } as React.CSSProperties}
          className={cn(
            "relative isolate inline-flex h-10 cursor-pointer items-center justify-center rounded-full px-7 text-[15px] font-bold whitespace-nowrap text-[color-mix(in_oklab,var(--slime)_22%,#06120a)] outline-none select-none",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
            className,
          )}
          {...props}
        >
          <svg aria-hidden className="absolute size-0">
            {/* Blur and threshold makes the blobs run together, then a light makes them wet. */}
            <filter id={filterId} x="0" y="0" width="100%" height="100%" colorInterpolationFilters="sRGB">
              <feGaussianBlur in="SourceGraphic" stdDeviation="3.2" result="blur" />
              <feColorMatrix in="blur" values="1 0 0 0 0 0 1 0 0 0 0 0 1 0 0 0 0 0 22 -10" result="goo" />
              <feGaussianBlur in="goo" stdDeviation="3" result="height" />
              <feSpecularLighting in="height" surfaceScale="5" specularConstant="0.95" specularExponent="26" lightingColor="#fbffe8" result="shine">
                <feDistantLight azimuth="248" elevation="48" />
              </feSpecularLighting>
              <feComposite in="shine" in2="goo" operator="in" result="wet" />
              <feComposite in="goo" in2="wet" operator="arithmetic" k1="0" k2="1" k3="1" k4="0" />
            </filter>
          </svg>
          <span
            ref={layerRef}
            aria-hidden
            className="pointer-events-none absolute -inset-x-4 -top-4 -bottom-16 -z-10"
            style={{ filter: `url(#${filterId})` }}
          >
            <motion.span
              key={`body-${squish}`}
              className="absolute inset-x-4 top-4 bottom-16 rounded-full bg-linear-to-b from-[color-mix(in_oklab,var(--slime)_88%,white)] to-[color-mix(in_oklab,var(--slime)_72%,#0b3b12)]"
              style={{ originY: 0.2 }}
              initial={false}
              animate={wobble}
              transition={wobbling}
            />
            {DRIPS.map(({ left, width, hang, reach }, i) => (
              <span
                key={left}
                className="absolute"
                style={{ left: `calc(1rem + (100% - 2rem) * ${left / 100})`, bottom: 64 - hang, width, height: hang + 18 }}
              >
                <motion.span
                  className="absolute inset-0 rounded-full bg-[color-mix(in_oklab,var(--slime)_74%,#0b3b12)]"
                  style={{ originY: 0 }}
                  initial={false}
                  animate={{ scaleY: near && !disabled ? reach : 1 }}
                  transition={
                    near
                      ? { duration: 1.6 + i * 0.25, ease: [0.3, 0, 0.3, 1], delay: i * 0.07 }
                      : { type: "spring", stiffness: 260, damping: 12 }
                  }
                />
                {/* A squeeze shakes one drop loose from every drip. */}
                {squish && !reduceMotion ? (
                  <motion.span
                    key={squish}
                    className="absolute bottom-0 left-1/2 rounded-full bg-[color-mix(in_oklab,var(--slime)_74%,#0b3b12)]"
                    style={{ width: width * 0.8, height: width * 0.95, marginLeft: width * -0.4 }}
                    initial={{ y: -6, scale: 1 }}
                    animate={{ y: [-6, 4, 52 - hang], scale: [1, 1, 0.35], scaleY: [1, 1.25, 1.4] }}
                    transition={{ duration: 0.55 + i * 0.05, delay: 0.1 + ((i * 3) % 5) * 0.05, times: [0, 0.3, 1], ease: ["easeOut", "easeIn"] }}
                  />
                ) : null}
              </span>
            ))}
          </span>
          <motion.span
            key={`label-${squish}`}
            className="inline-block"
            initial={false}
            animate={wobble}
            transition={wobbling}
          >
            {children ?? label}
          </motion.span>
        </Button>
      </MotionConfig>
    );
  },
);

SlimeButton.displayName = "SlimeButton";

export default SlimeButton;
