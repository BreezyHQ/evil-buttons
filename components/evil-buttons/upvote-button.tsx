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

export type Vote = "up" | "down" | null;

export interface UpvoteButtonProps
  extends Omit<React.HTMLAttributes<HTMLDivElement>, "defaultValue" | "onChange"> {
  /** Score before the visitor's own vote. */
  score?: number;
  /** The current vote (controlled). */
  vote?: Vote;
  /** The starting vote (uncontrolled). */
  defaultVote?: Vote;
  /** Fired with the next vote on click. Clicking the same arrow again clears it. */
  onVoteChange?: (vote: Vote) => void;
  disabled?: boolean;
}

const ARROW = "M9.2 19.5v-7H5.6c-.9 0-1.3-1-.7-1.7l6.4-6.9c.4-.4 1-.4 1.4 0l6.4 6.9c.6.7.2 1.7-.7 1.7h-3.6v7c0 .6-.4 1-1 1h-3.6c-.6 0-1-.4-1-1Z";

/** Crouch, shoot out of the pill, then come back in from the other side. */
const ARROW_STATES = {
  fired: {
    y: [0, 4, -28, -36, 28, -2, 0],
    scaleY: [1, 0.72, 1.25, 1.2, 1.1, 0.94, 1],
    opacity: [1, 1, 1, 0, 0, 1, 1],
    transition: {
      duration: 0.68,
      times: [0, 0.16, 0.38, 0.5, 0.51, 0.84, 1],
      ease: "easeOut" as const,
    },
  },
  rest: { y: 0, scaleY: 1, opacity: 1, transition: { duration: 0.15 } },
};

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

function Arrow({ active, color }: { active: boolean; color: string }) {
  return (
    <motion.svg
      viewBox="0 0 24 24"
      stroke="currentColor"
      strokeWidth={1.8}
      strokeLinejoin="round"
      className="block size-5 overflow-visible"
      variants={ARROW_STATES}
      initial={false}
      animate={active ? "fired" : "rest"}
    >
      {/* An outline in the pill's color: only shows once the arrow is outside it. */}
      {active ? <path d={ARROW} fill="none" stroke={color} strokeWidth={5} /> : null}
      <path
        d={ARROW}
        className={cn("transition-[fill] duration-150", active ? "fill-current" : "fill-transparent")}
      />
    </motion.svg>
  );
}

const SIDE = cn(
  "grid size-9 flex-none cursor-pointer place-items-center rounded-full outline-none select-none",
  "transition-colors duration-150 hover:bg-black/10 active:bg-black/18 dark:hover:bg-white/14 dark:active:bg-white/22",
  "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
  "disabled:cursor-not-allowed disabled:opacity-50",
);

export const UpvoteButton = React.forwardRef<HTMLDivElement, UpvoteButtonProps>(
  (
    {
      score = 665,
      vote: voteProp,
      defaultVote = null,
      onVoteChange,
      disabled,
      className,
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion() ?? false;
    const [voteState, setVoteState] = React.useState<Vote>(defaultVote);
    const vote = voteProp === undefined ? voteState : voteProp;

    // The arrow's kick moves the whole pill.
    const kick = useMotionValue(0);
    const previousRef = React.useRef(vote);
    React.useEffect(() => {
      if (previousRef.current === vote) return;
      previousRef.current = vote;
      if (reduceMotion || vote === null) return;
      const away = vote === "up" ? -1 : 1;
      const controls = animate(kick, [0, away * -3, away * 5, 0], {
        delay: 0.08,
        duration: 0.55,
        times: [0, 0.2, 0.55, 1],
        ease: "easeOut",
      });
      return () => {
        controls.stop();
        kick.set(0);
      };
    }, [kick, reduceMotion, vote]);

    const choose = (side: "up" | "down") => {
      const next = vote === side ? null : side;
      if (voteProp === undefined) setVoteState(next);
      onVoteChange?.(next);
    };

    const total = score + (vote === "up" ? 1 : vote === "down" ? -1 : 0);
    const reserve = Math.max(
      ...[score - 1, score, score + 1].map((n) => n.toLocaleString("en-US").length),
    );

    return (
      <MotionConfig reducedMotion="user">
        <div
          ref={ref}
          role="group"
          aria-label="Vote"
          className={cn("inline-flex h-9 text-sm font-semibold", className)}
          {...props}
        >
          <motion.div
            className={cn(
              "inline-flex h-full items-center rounded-full transition-colors duration-250",
              vote === "up"
                ? "bg-[#d93a00] text-white"
                : vote === "down"
                  ? "bg-[#6a5cff] text-white"
                  : "bg-neutral-200 text-neutral-900 dark:bg-neutral-800 dark:text-neutral-50",
            )}
            style={{ y: kick }}
          >
            <Button
              type="button"
              disabled={disabled}
              aria-pressed={vote === "up"}
              aria-label="Upvote"
              onClick={() => choose("up")}
              className={SIDE}
            >
              <Arrow active={vote === "up"} color="#d93a00" />
            </Button>
            <span className="sr-only" aria-live="polite">{`Score ${total.toLocaleString("en-US")}`}</span>
            <RollingCount value={total} reserve={reserve} />
            <Button
              type="button"
              disabled={disabled}
              aria-pressed={vote === "down"}
              aria-label="Downvote"
              onClick={() => choose("down")}
              className={SIDE}
            >
              <span aria-hidden className="rotate-180">
                <Arrow active={vote === "down"} color="#6a5cff" />
              </span>
            </Button>
          </motion.div>
        </div>
      </MotionConfig>
    );
  },
);

UpvoteButton.displayName = "UpvoteButton";

export default UpvoteButton;
