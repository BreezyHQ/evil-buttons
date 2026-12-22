"use client";

import * as React from "react";
import { animate, motion, MotionConfig, useMotionValue, useReducedMotion } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface GetButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  /** Label before the download. */
  label?: React.ReactNode;
  /** Label once it has finished. */
  openLabel?: React.ReactNode;
  /** Real progress from 0 to 1. Leave it out to play a pretend download. */
  progress?: number;
  /** Length of the pretend download in milliseconds. */
  duration?: number;
  /** Milliseconds before the button goes back to the start. Leave it out to stay on `openLabel`. */
  resetAfter?: number;
  /** Fired when the download starts. */
  onGet?: () => void;
  /** Fired when a click during the download cancels it. */
  onCancel?: () => void;
  /** Fired when the download has finished. */
  onReady?: () => void;
  /** Fired on click once the download has finished. */
  onOpen?: () => void;
}

type Phase = "idle" | "loading" | "ready";

export const GetButton = React.forwardRef<HTMLButtonElement, GetButtonProps>(
  (
    {
      children,
      label = "GET",
      openLabel = "OPEN",
      progress,
      duration = 3200,
      resetAfter,
      onGet,
      onCancel,
      onReady,
      onOpen,
      onClick,
      className,
      disabled,
      type = "button",
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion() ?? false;
    const [phase, setPhase] = React.useState<Phase>("idle");
    const ring = useMotionValue(0);

    // Read through a ref, so an inline callback doesn't restart the download.
    const onReadyRef = React.useRef(onReady);
    React.useEffect(() => {
      onReadyRef.current = onReady;
    });

    const pretend = progress === undefined;
    React.useEffect(() => {
      if (phase !== "loading") return;
      const finish = () => {
        setPhase("ready");
        onReadyRef.current?.();
      };
      if (!pretend) {
        const controls = animate(ring, Math.min(1, Math.max(0, progress)), {
          duration: 0.25,
          ease: "easeOut",
          onComplete: () => {
            if (progress >= 1) finish();
          },
        });
        return () => controls.stop();
      }
      // Almost there, a long think, and then it slips back before finishing.
      const controls = reduceMotion
        ? animate(ring, [0, 1], { duration: duration / 1000, ease: "linear", onComplete: finish })
        : animate(ring, [0, 0.34, 0.4, 0.92, 0.92, 0.64, 0.66, 1], {
            duration: duration / 1000,
            times: [0, 0.16, 0.3, 0.5, 0.66, 0.74, 0.84, 1],
            ease: "easeInOut",
            onComplete: finish,
          });
      return () => controls.stop();
    }, [duration, phase, pretend, progress, reduceMotion, ring]);

    React.useEffect(() => {
      if (phase !== "ready" || resetAfter === undefined) return;
      const timer = window.setTimeout(() => setPhase("idle"), resetAfter);
      return () => window.clearTimeout(timer);
    }, [phase, resetAfter]);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (disabled || event.defaultPrevented) return;
      if (phase === "idle") {
        ring.set(0);
        setPhase("loading");
        onGet?.();
      } else if (phase === "loading") {
        setPhase("idle");
        onCancel?.();
      } else {
        onOpen?.();
      }
    };

    const loading = phase === "loading";
    const start = children ?? label;

    return (
      <MotionConfig reducedMotion="user">
        <Button
          ref={ref}
          type={type}
          disabled={disabled}
          aria-busy={loading || undefined}
          aria-label={loading ? "Cancel download" : undefined}
          data-phase={phase}
          onClick={handleClick}
          className={cn(
            "group/get relative inline-flex h-9 min-w-20 cursor-pointer items-center justify-center rounded-full px-5 text-sm font-bold whitespace-nowrap text-[#005bd3] outline-none select-none dark:text-[#5ab0ff]",
            "transition-[scale] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)] active:scale-[0.95] active:duration-100 active:ease-out motion-reduce:active:scale-100",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
            className,
          )}
          {...props}
        >
          {/* The pill folds into the ring. The button itself never changes size. */}
          <span
            aria-hidden
            className={cn(
              "absolute inset-y-0 rounded-full bg-neutral-200 transition-[left,right,opacity] duration-400 ease-[cubic-bezier(0.32,0.72,0,1)] group-hover/get:bg-neutral-300 motion-reduce:transition-[opacity] dark:bg-neutral-800 dark:group-hover/get:bg-neutral-700",
              loading ? "inset-x-[calc(50%-18px)] opacity-0" : "inset-x-0 opacity-100",
            )}
          />
          <motion.svg
            aria-hidden
            viewBox="0 0 36 36"
            className="absolute top-0 left-1/2 -ml-4.5 size-9"
            initial={false}
            animate={{ opacity: loading ? 1 : 0, scale: loading ? 1 : 0.8 }}
            transition={{ duration: 0.2, delay: loading ? 0.16 : 0 }}
          >
            <circle cx="18" cy="18" r="15.5" fill="none" strokeWidth="3" className="stroke-neutral-300 dark:stroke-neutral-700" />
            <motion.circle
              cx="18"
              cy="18"
              r="15.5"
              fill="none"
              stroke="currentColor"
              strokeWidth="3"
              strokeLinecap="round"
              transform="rotate(-90 18 18)"
              style={{ pathLength: ring }}
            />
            <rect x="13.5" y="13.5" width="9" height="9" rx="2" fill="currentColor" />
          </motion.svg>

          <span className="relative grid place-items-center">
            {([
              ["idle", start],
              ["ready", openLabel],
            ] as const).map(([key, text]) => (
              <motion.span
                key={key}
                aria-hidden={phase !== key}
                className="[grid-area:1/1]"
                initial={false}
                animate={phase === key ? { opacity: 1, scale: 1 } : { opacity: 0, scale: 0.7 }}
                transition={
                  phase === key
                    ? { type: "spring", stiffness: 420, damping: 22, delay: 0.12 }
                    : { duration: 0.12 }
                }
              >
                {text}
              </motion.span>
            ))}
          </span>
          <span role="status" className="sr-only">
            {phase === "ready" ? "Downloaded" : ""}
          </span>
        </Button>
      </MotionConfig>
    );
  },
);

GetButton.displayName = "GetButton";

export default GetButton;
