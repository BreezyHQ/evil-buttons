"use client";

import * as React from "react";
import { motion, MotionConfig } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface RansomButtonProps
  extends Omit<React.ButtonHTMLAttributes<HTMLButtonElement>, "children"> {
  /** The demand. Plain text only, since every letter is its own cutting. */
  label?: string;
}

/** Clippings from different papers. */
const CUTTINGS = [
  "bg-[#efe6d2] text-[#1b1713] [font-family:Georgia,serif] font-bold",
  "bg-[#c8261b] text-[#fff4e6] [font-family:Impact,'Arial_Narrow',sans-serif] uppercase",
  "bg-[#2b2831] text-[#f4eee2] [font-family:'Times_New_Roman',serif] italic font-bold",
  "bg-[#f4c22b] text-[#17151a] [font-family:'Arial_Black',Arial,sans-serif] font-black uppercase",
  "bg-[#dde3e8] text-[#17151a] [font-family:'Courier_New',monospace] font-bold",
  "bg-[#1d5f6b] text-[#f7efdd] [font-family:Georgia,serif] font-bold uppercase",
  "bg-[#d9d2c3] text-[#a81d14] [font-family:Impact,'Arial_Narrow',sans-serif]",
  "bg-[#e88fa2] text-[#231016] [font-family:'Trebuchet_MS',sans-serif] font-bold uppercase",
  "bg-[#2b2831] text-[#f4c22b] [font-family:'Arial_Black',Arial,sans-serif] font-black",
];

/** Cut out by hand, in a hurry. */
const CUTS = [
  "polygon(4% 6%, 52% 0%, 97% 5%, 100% 58%, 95% 98%, 40% 95%, 2% 100%, 0% 44%)",
  "polygon(0% 0%, 46% 5%, 100% 1%, 95% 50%, 99% 96%, 54% 100%, 5% 95%, 3% 52%)",
  "polygon(6% 2%, 95% 0%, 100% 40%, 96% 100%, 48% 96%, 0% 98%, 3% 60%, 0% 22%)",
  "polygon(0% 8%, 38% 2%, 92% 0%, 97% 46%, 100% 92%, 60% 97%, 8% 100%, 5% 48%)",
];

/** The same scatter for the same letter every time, from 0 to 1. */
const scatter = (seed: number) => {
  const value = Math.sin(seed * 127.1 + 11.7) * 43758.5453;
  // Rounded, so the server and the browser agree on every digit.
  return Math.round((value - Math.floor(value)) * 100) / 100;
};

/** Same letter, same width, whatever it was cut from. */
const width = (letter: string) =>
  /[mwMW]/.test(letter) ? 31 : /[iljtfrI1!.,']/.test(letter) ? 19 : 24;

export const RansomButton = React.forwardRef<HTMLButtonElement, RansomButtonProps>(
  (
    { label = "Pay up", onClick, className, disabled, type = "button", ...props },
    ref,
  ) => {
    const wordRef = React.useRef<HTMLSpanElement>(null);
    // Which note this is. Every click glues a new one.
    const [note, setNote] = React.useState(0);
    const [near, setNear] = React.useState(false);
    const letters = Array.from(label);

    React.useEffect(() => {
      const button = wordRef.current?.closest("button");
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
      setNote(note + 1);
    };

    return (
      <MotionConfig reducedMotion="user">
        <Button
          ref={ref}
          type={type}
          disabled={disabled}
          aria-label={label}
          onClick={handleClick}
          className={cn(
            "inline-flex h-11 cursor-pointer items-center justify-center rounded-[4px] px-1 whitespace-nowrap outline-none select-none",
            "transition-[scale] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)] active:scale-[0.96] active:duration-100 motion-reduce:active:scale-100",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
            className,
          )}
          {...props}
        >
          <span ref={wordRef} aria-hidden className="inline-flex items-center">
            {letters.map((letter, i) => {
              if (!letter.trim()) return <span key={i} className="w-3" />;
              const seed = i * 3 + note * 17 + 1;
              // Neighbours never come from the same paper.
              const paper = (Math.floor(scatter(note + 90) * 9) + i * 4 + note * 2) % CUTTINGS.length;
              const lean = Math.round((scatter(seed) - 0.5) * 18);
              const lift = Math.round((scatter(seed + 5) - 0.5) * 7);
              const big = scatter(seed + 9);
              return (
                <motion.span
                  key={`${i}-${note}`}
                  className={cn("-mx-px grid flex-none place-items-center leading-none", CUTTINGS[paper])}
                  style={{
                    width: width(letter),
                    height: Math.round(28 + big * 8),
                    fontSize: Math.round(18 + big * 6),
                    clipPath: CUTS[Math.floor(scatter(seed + 2) * CUTS.length)],
                    zIndex: i % 2,
                  }}
                  // Slapped on one by one. The first note is already dry.
                  initial={
                    note
                      ? { y: lift - 16, rotate: lean + (scatter(seed + 3) - 0.5) * 90, scale: 1.7, opacity: 0 }
                      : false
                  }
                  animate={{
                    y: near ? lift * -1.1 : lift,
                    rotate: near ? lean * -1 + (scatter(seed + 7) - 0.5) * 8 : lean,
                    scale: 1,
                    opacity: 1,
                  }}
                  transition={{
                    type: "spring",
                    stiffness: 620,
                    damping: 26,
                    delay: near && !note ? i * 0.015 : note ? i * 0.045 : 0,
                    opacity: { duration: 0.05, delay: note ? i * 0.045 : 0 },
                  }}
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

RansomButton.displayName = "RansomButton";

export default RansomButton;
