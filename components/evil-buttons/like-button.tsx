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

export type LikeValue = "like" | "dislike" | null;

export interface LikeButtonProps
  extends Omit<React.HTMLAttributes<HTMLDivElement>, "defaultValue" | "onChange"> {
  /** Likes before the visitor's own. One is added while liked. */
  count?: number;
  /** The current vote (controlled). */
  value?: LikeValue;
  /** The starting vote (uncontrolled). */
  defaultValue?: LikeValue;
  /** Fired with the next vote on click. Clicking the same side again clears it. */
  onValueChange?: (value: LikeValue) => void;
  disabled?: boolean;
}

// thumbs-up from Lucide, ISC License.
const THUMB =
  "M15 5.88 14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2.76a2 2 0 0 0 1.79-1.11L12 2a3.13 3.13 0 0 1 3 3.88Z";

const SPARKS = ["#ff0033", "#ff2791", "#ffb020", "#ff0033", "#ff2791", "#ffb020", "#ff0033"];

/** The thumb winds up, then swings. The other one is knocked into the air. */
const THUMB_STATES = {
  on: {
    rotate: [0, 16, -24, 6, 0],
    scale: [1, 0.86, 1.24, 0.97, 1],
    y: 0,
    transition: { duration: 0.55, times: [0, 0.2, 0.48, 0.75, 1] },
  },
  knocked: {
    rotate: [0, -14, 8, 0],
    scale: 1,
    y: [0, -9, 1, 0],
    transition: { duration: 0.5, delay: 0.16, times: [0, 0.4, 0.8, 1] },
  },
  off: { rotate: 0, scale: 1, y: 0, transition: { duration: 0.2 } },
};

function Thumb({ state, filled }: { state: keyof typeof THUMB_STATES; filled: boolean }) {
  return (
    <motion.svg
      viewBox="0 0 24 24"
      stroke="currentColor"
      strokeWidth={1.8}
      strokeLinecap="round"
      strokeLinejoin="round"
      className="block size-5 overflow-visible"
      style={{ originX: 0.2, originY: 0.9 }}
      variants={THUMB_STATES}
      initial={false}
      animate={state}
    >
      <path
        d={THUMB}
        className={cn(
          "transition-[fill] duration-150",
          filled ? "fill-current" : "fill-transparent",
        )}
      />
      {/* The cuff stays readable on a filled thumb by turning into a gap. */}
      <path d="M7 10v12" className={filled ? "stroke-neutral-200 dark:stroke-neutral-800" : ""} />
    </motion.svg>
  );
}

const ROLL = {
  enter: (up: boolean) => ({ y: up ? "80%" : "-80%", opacity: 0 }),
  rest: { y: "0%", opacity: 1 },
  exit: (up: boolean) => ({ y: up ? "-80%" : "80%", opacity: 0 }),
};

/** Rolls only the digits that change. `reserve` keeps room for the longest total. */
function RollingCount({ value, reserve }: { value: number; reserve: number }) {
  const [shown, setShown] = React.useState({ value, up: true });
  if (shown.value !== value) setShown({ value, up: value > shown.value });

  const chars = value.toLocaleString("en-US").split("");
  return (
    <span
      aria-hidden
      className="inline-flex justify-center tabular-nums"
      style={{ minWidth: `${reserve}ch` }}
    >
      {chars.map((char, i) => (
        <span key={chars.length - i} className="inline-grid h-5 overflow-hidden leading-5">
          <AnimatePresence initial={false} custom={shown.up}>
            <motion.span
              key={char}
              custom={shown.up}
              variants={ROLL}
              initial="enter"
              animate="rest"
              exit="exit"
              transition={{ type: "spring", stiffness: 380, damping: 28 }}
              className="[grid-area:1/1]"
            >
              {char}
            </motion.span>
          </AnimatePresence>
        </span>
      ))}
    </span>
  );
}

const SIDE = cn(
  "relative inline-flex h-full cursor-pointer items-center justify-center outline-none select-none",
  "transition-colors duration-150 hover:bg-black/8 active:bg-black/14 dark:hover:bg-white/10 dark:active:bg-white/18",
  "focus-visible:z-10 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
  "disabled:cursor-not-allowed disabled:opacity-50",
);

export const LikeButton = React.forwardRef<HTMLDivElement, LikeButtonProps>(
  (
    {
      count = 4269,
      value: valueProp,
      defaultValue = null,
      onValueChange,
      disabled,
      className,
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion() ?? false;
    const [valueState, setValueState] = React.useState<LikeValue>(defaultValue);
    const value = valueProp === undefined ? valueState : valueProp;

    // Counts the votes that really happened, so each burst plays once.
    const [vote, setVote] = React.useState({ value, plays: 0 });
    if (vote.value !== value) setVote({ value, plays: vote.plays + 1 });

    // The pill is a seesaw: whichever side is hit goes down.
    const tilt = useMotionValue(0);
    const previousRef = React.useRef(value);
    React.useEffect(() => {
      if (previousRef.current === value) return;
      previousRef.current = value;
      if (reduceMotion || value === null) return;
      const side = value === "like" ? -1 : 1;
      const controls = animate(tilt, [0, side * 7, side * -2.5, 0], {
        delay: 0.14,
        duration: 0.55,
        times: [0, 0.3, 0.65, 1],
        ease: "easeOut",
      });
      return () => {
        controls.stop();
        tilt.set(0);
      };
    }, [reduceMotion, tilt, value]);

    const choose = (side: "like" | "dislike") => {
      const next = value === side ? null : side;
      if (valueProp === undefined) setValueState(next);
      onValueChange?.(next);
    };

    const total = count + (value === "like" ? 1 : 0);
    const reserve = (count + 1).toLocaleString("en-US").length;

    return (
      <MotionConfig reducedMotion="user">
        <div
          ref={ref}
          role="group"
          aria-label="Rate this"
          className={cn("group/like inline-flex h-9 text-sm font-medium", className)}
          {...props}
        >
          <motion.div
            className="inline-flex h-full items-center rounded-full bg-neutral-200 text-neutral-900 dark:bg-neutral-800 dark:text-neutral-50"
            style={{ rotate: tilt }}
          >
            <Button
              type="button"
              disabled={disabled}
              aria-pressed={value === "like"}
              aria-label={`Like, ${total.toLocaleString("en-US")} likes`}
              onClick={() => choose("like")}
              className={cn(SIDE, "gap-2 rounded-l-full pr-3.5 pl-3.5")}
            >
              {/* It leans away while the cursor is on the other thumb. */}
              <span
                aria-hidden
                className="relative origin-bottom transition-[rotate] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)] motion-safe:[@media(hover:hover)]:group-has-[[data-side=dislike]:hover]/like:-rotate-14"
              >
                <Thumb
                  state={value === "like" ? "on" : value === "dislike" ? "knocked" : "off"}
                  filled={value === "like"}
                />
                {value === "like" && vote.plays > 0 && !reduceMotion ? (
                  <span key={vote.plays} className="pointer-events-none absolute top-1/2 left-1/2">
                    {SPARKS.map((color, i) => {
                      const angle = -165 + i * 25;
                      return (
                        <span key={i} className="absolute" style={{ rotate: `${angle}deg` }}>
                          <motion.span
                            className="absolute -top-px h-0.5 w-1.5 rounded-full"
                            style={{ backgroundColor: color }}
                            initial={{ x: 9, scaleX: 0, opacity: 1 }}
                            animate={{
                              x: [9, 17, i % 2 ? 23 : 28],
                              scaleX: [0, 1.3, 0.3],
                              opacity: [1, 1, 0],
                            }}
                            transition={{ delay: 0.2, duration: 0.5, ease: "easeOut" }}
                          />
                        </span>
                      );
                    })}
                  </span>
                ) : null}
              </span>
              <RollingCount value={total} reserve={reserve} />
            </Button>

            <span aria-hidden className="h-5 w-px flex-none bg-black/15 dark:bg-white/20" />

            <Button
              type="button"
              disabled={disabled}
              data-side="dislike"
              aria-pressed={value === "dislike"}
              aria-label="Dislike"
              onClick={() => choose("dislike")}
              className={cn(SIDE, "rounded-r-full pr-3.5 pl-3")}
            >
              <span aria-hidden className="block -scale-y-100">
                <Thumb
                  state={value === "dislike" ? "on" : "off"}
                  filled={value === "dislike"}
                />
              </span>
            </Button>
          </motion.div>
        </div>
      </MotionConfig>
    );
  },
);

LikeButton.displayName = "LikeButton";

export default LikeButton;
