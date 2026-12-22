"use client";

import * as React from "react";
import { AnimatePresence, motion, MotionConfig, useReducedMotion } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface HeartButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  /** Likes before the visitor's own. One is added while liked. Leave it out for the heart alone. */
  count?: number;
  /** Whether it is liked (controlled). */
  liked?: boolean;
  /** Whether it starts out liked (uncontrolled). */
  defaultLiked?: boolean;
  /** Fired with the next state on click. */
  onLikedChange?: (liked: boolean) => void;
}

// heart from Lucide, ISC License.
const HEART =
  "M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5";

const CONFETTI = ["#f91880", "#8b5cf6", "#22c1ee", "#ffb020", "#f91880", "#10b981", "#8b5cf6"];

/** The two sides of the crack. */
const HALVES = [
  { side: -1, clip: "polygon(-10% -10%, 50% -10%, 42% 34%, 60% 52%, 42% 70%, 50% 110%, -10% 110%)" },
  { side: 1, clip: "polygon(110% -10%, 50% -10%, 42% 34%, 60% 52%, 42% 70%, 50% 110%, 110% 110%)" },
];

const FILL_STATES = {
  liked: {
    scale: [0, 1.32, 0.88, 1.06, 1],
    opacity: 1,
    transition: {
      delay: 0.14,
      duration: 0.55,
      times: [0, 0.35, 0.6, 0.8, 1],
      opacity: { delay: 0.14, duration: 0 },
    },
  },
  plain: { scale: 0, opacity: 0, transition: { duration: 0 } },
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

export const HeartButton = React.forwardRef<HTMLButtonElement, HeartButtonProps>(
  (
    {
      count,
      liked: likedProp,
      defaultLiked = false,
      onLikedChange,
      onClick,
      className,
      disabled,
      type = "button",
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion() ?? false;
    const [likedState, setLikedState] = React.useState(defaultLiked);
    const liked = likedProp ?? likedState;

    // Counts real changes, so each burst or break plays once.
    const [beat, setBeat] = React.useState({ liked, plays: 0 });
    if (beat.liked !== liked) setBeat({ liked, plays: beat.plays + 1 });
    const playing = beat.plays > 0 && !reduceMotion;

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (disabled || event.defaultPrevented) return;
      if (likedProp === undefined) setLikedState(!liked);
      onLikedChange?.(!liked);
    };

    const total = (count ?? 0) + (liked ? 1 : 0);

    return (
      <MotionConfig reducedMotion="user">
        <Button
          ref={ref}
          type={type}
          disabled={disabled}
          aria-pressed={liked}
          aria-label={count === undefined ? "Like" : `Like, ${total.toLocaleString("en-US")} likes`}
          onClick={handleClick}
          className={cn(
            "group/heart inline-flex h-9 cursor-pointer items-center justify-center gap-0.5 rounded-full text-sm font-medium outline-none select-none",
            "text-neutral-600 transition-colors duration-200 hover:text-[#d30f69] dark:text-neutral-400 dark:hover:text-[#f91880]",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
            count !== undefined && "pr-2.5",
            liked && "text-[#d30f69] dark:text-[#f91880]",
            className,
          )}
          {...props}
        >
          <span
            aria-hidden
            className="grid size-9 flex-none place-items-center rounded-full transition-[background-color,scale] duration-200 group-hover/heart:bg-[#f91880]/12 group-active/heart:scale-90 motion-reduce:group-active/heart:scale-100"
          >
            <span className="relative size-5">
              {/* The empty heart. After a break it only comes back once the pieces have dropped. */}
              <motion.svg
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth={1.9}
                strokeLinecap="round"
                strokeLinejoin="round"
                className="absolute inset-0 size-full"
                initial={false}
                animate={{ opacity: liked ? 0 : 1, scale: liked ? 0.4 : 1 }}
                transition={{ duration: 0.16, delay: !liked && playing ? 0.3 : 0 }}
              >
                <path d={HEART} />
              </motion.svg>
              <motion.svg
                viewBox="0 0 24 24"
                className="absolute inset-0 size-full overflow-visible fill-[#f91880]"
                variants={FILL_STATES}
                initial={false}
                animate={liked ? "liked" : "plain"}
              >
                <path d={HEART} />
              </motion.svg>

              {liked && playing ? (
                <span key={beat.plays} className="pointer-events-none absolute inset-0">
                  <motion.span
                    className="absolute -inset-2 rounded-full border-solid border-[#f91880]"
                    initial={{ scale: 0, borderWidth: 18, opacity: 0.9 }}
                    animate={{ scale: 1, borderWidth: 0, opacity: 0.4 }}
                    transition={{ duration: 0.38, ease: "easeOut" }}
                  />
                  {CONFETTI.map((color, i) => (
                    <span
                      key={i}
                      className="absolute top-1/2 left-1/2"
                      style={{ rotate: `${-90 + (i * 360) / CONFETTI.length}deg` }}
                    >
                      {[0, 1].map((small) => (
                        <motion.span
                          key={small}
                          className={cn(
                            "absolute rounded-full",
                            small ? "top-1 size-0.75" : "-top-0.5 size-1",
                          )}
                          style={{ backgroundColor: small ? CONFETTI[(i + 3) % 7] : color }}
                          initial={{ x: 8, scale: 0 }}
                          animate={{ x: small ? [8, 16, 19] : [8, 19, 24], scale: [0, 1, 0] }}
                          transition={{ delay: 0.16, duration: 0.6, ease: "easeOut" }}
                        />
                      ))}
                    </span>
                  ))}
                </span>
              ) : null}

              {/* Taking a like back breaks it. */}
              {!liked && playing ? (
                <span key={beat.plays} className="pointer-events-none absolute inset-0">
                  {HALVES.map(({ side, clip }) => (
                    <motion.svg
                      key={side}
                      viewBox="0 0 24 24"
                      className="absolute inset-0 size-full fill-[#f91880]"
                      style={{ clipPath: clip, originX: 0.5, originY: 1 }}
                      initial={{ x: 0, y: 0, rotate: 0, opacity: 1 }}
                      animate={{
                        x: [0, side * 1.5, side * 2, side * 9],
                        y: [0, 0, 0, 20],
                        rotate: [0, side * 10, side * 12, side * 58],
                        opacity: [1, 1, 1, 0],
                      }}
                      transition={{ duration: 0.7, times: [0, 0.16, 0.36, 1], ease: ["easeOut", "linear", "easeIn"] }}
                    >
                      <path d={HEART} />
                    </motion.svg>
                  ))}
                </span>
              ) : null}
            </span>
          </span>
          {count !== undefined ? (
            <RollingCount value={total} reserve={(count + 1).toLocaleString("en-US").length} />
          ) : null}
        </Button>
      </MotionConfig>
    );
  },
);

HeartButton.displayName = "HeartButton";

export default HeartButton;
