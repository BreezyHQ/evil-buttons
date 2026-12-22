"use client";

import * as React from "react";
import { motion, MotionConfig, useReducedMotion } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface SubscribeButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  /** Label before subscribing. */
  label?: React.ReactNode;
  /** Label after subscribing. */
  subscribedLabel?: React.ReactNode;
  /** Whether the visitor is subscribed (controlled). */
  subscribed?: boolean;
  /** Whether it starts out subscribed (uncontrolled). */
  defaultSubscribed?: boolean;
  /** Fired with the next state on click. */
  onSubscribedChange?: (subscribed: boolean) => void;
}

/** Bell from Lucide, ISC License. The clapper swings on its own. */
function Bell({ ringing }: { ringing: boolean }) {
  const swing = (angles: number[], delay = 0) =>
    ringing
      ? { rotate: angles, transition: { duration: 1.1, delay: 0.22 + delay, ease: "easeInOut" as const } }
      : { rotate: 0, transition: { duration: 0 } };

  return (
    <motion.svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.9}
      strokeLinecap="round"
      strokeLinejoin="round"
      className="block size-4.5 overflow-visible"
      style={{ originX: 0.5, originY: 0.08 }}
      initial={false}
      animate={swing([0, 26, -22, 17, -12, 7, -3, 0])}
    >
      <path d="M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326" />
      <motion.path
        d="M10.268 21a2 2 0 0 0 3.464 0"
        style={{ originX: 0.5, originY: -4 }}
        initial={false}
        animate={swing([0, -12, 14, -11, 8, -4, 2, 0], 0.05)}
      />
    </motion.svg>
  );
}

export const SubscribeButton = React.forwardRef<HTMLButtonElement, SubscribeButtonProps>(
  (
    {
      children,
      label = "Subscribe",
      subscribedLabel = "Subscribed",
      subscribed: subscribedProp,
      defaultSubscribed = false,
      onSubscribedChange,
      onClick,
      className,
      disabled,
      type = "button",
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion() ?? false;
    const [subscribedState, setSubscribedState] = React.useState(defaultSubscribed);
    const subscribed = subscribedProp ?? subscribedState;

    // Counts real changes, so the sweep and the falling bell each play once.
    const [change, setChange] = React.useState({ subscribed, plays: 0 });
    if (change.subscribed !== subscribed) setChange({ subscribed, plays: change.plays + 1 });
    const playing = change.plays > 0 && !reduceMotion;

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (disabled || event.defaultPrevented) return;
      if (subscribedProp === undefined) setSubscribedState(!subscribed);
      onSubscribedChange?.(!subscribed);
    };

    return (
      <MotionConfig reducedMotion="user">
        <Button
          ref={ref}
          type={type}
          disabled={disabled}
          aria-pressed={subscribed}
          onClick={handleClick}
          className={cn(
            "relative isolate inline-flex h-9 cursor-pointer items-center justify-center rounded-full px-4 text-sm font-medium whitespace-nowrap outline-none select-none",
            "transition-[background-color,color,scale] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)]",
            "active:scale-[0.96] active:duration-100 active:ease-out motion-reduce:active:scale-100",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
            subscribed
              ? "bg-neutral-200 text-neutral-900 hover:bg-neutral-300 dark:bg-neutral-800 dark:text-neutral-50 dark:hover:bg-neutral-700"
              : "bg-neutral-950 text-neutral-50 hover:bg-neutral-800 dark:bg-neutral-50 dark:text-neutral-950 dark:hover:bg-neutral-200",
            className,
          )}
          {...props}
        >
          {subscribed && playing ? (
            <span
              key={change.plays}
              aria-hidden
              className="pointer-events-none absolute inset-0 -z-10 overflow-hidden rounded-[inherit]"
            >
              <motion.span
                className="absolute inset-0 bg-linear-to-r from-transparent via-[#ff0033] via-40% to-[#ff2791] mask-[linear-gradient(90deg,transparent,#000_40%,#000_70%,transparent)]"
                initial={{ x: "-100%" }}
                animate={{ x: "100%" }}
                transition={{ duration: 0.7, ease: [0.4, 0, 0.4, 1] }}
              />
            </span>
          ) : null}

          {/* Both labels share one cell, so the width never changes. */}
          <span className="grid place-items-center">
            <motion.span
              aria-hidden={subscribed}
              className="[grid-area:1/1]"
              initial={false}
              animate={subscribed ? { opacity: 0, y: -8 } : { opacity: 1, y: 0 }}
              transition={{ duration: 0.2, ease: "easeOut" }}
            >
              {children ?? label}
            </motion.span>
            <span aria-hidden={!subscribed} className="inline-flex items-center gap-1.5 [grid-area:1/1]">
              <span aria-hidden className="relative size-4.5 flex-none">
                <motion.span
                  className="absolute inset-0"
                  initial={false}
                  animate={subscribed ? { opacity: 1, scale: 1 } : { opacity: 0, scale: 0.4 }}
                  transition={
                    subscribed
                      ? { type: "spring", stiffness: 460, damping: 20, delay: 0.1 }
                      : { duration: 0 }
                  }
                >
                  <Bell ringing={subscribed && change.plays > 0} />
                </motion.span>
                {/* Unsubscribe, and the bell comes off its hook. */}
                {!subscribed && playing ? (
                  <motion.span
                    key={change.plays}
                    className="pointer-events-none absolute inset-0 text-neutral-500"
                    initial={{ x: 0, y: 0, rotate: 0, opacity: 1 }}
                    animate={{
                      x: [0, -1, -12],
                      y: [0, -7, 44],
                      rotate: [0, 14, -150],
                      opacity: [1, 1, 0],
                    }}
                    transition={{
                      duration: 0.75,
                      times: [0, 0.24, 1],
                      ease: ["easeOut", "easeIn"],
                      opacity: { duration: 0.75, times: [0, 0.7, 1] },
                    }}
                  >
                    <Bell ringing={false} />
                  </motion.span>
                ) : null}
              </span>
              <motion.span
                initial={false}
                animate={subscribed ? { opacity: 1, y: 0 } : { opacity: 0, y: 8 }}
                transition={{ duration: 0.2, ease: "easeOut" }}
              >
                {subscribedLabel}
              </motion.span>
            </span>
          </span>
        </Button>
      </MotionConfig>
    );
  },
);

SubscribeButton.displayName = "SubscribeButton";

export default SubscribeButton;
