"use client";

import * as React from "react";
import { motion, MotionConfig } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface SendButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  /** Label used when no children are provided. */
  label?: React.ReactNode;
  /** Label once the message has landed. */
  deliveredLabel?: React.ReactNode;
  /** Label once it has been read. */
  seenLabel?: React.ReactNode;
  /** Label once the reply doesn't come. */
  ghostedLabel?: React.ReactNode;
  /** Play the whole sad story. Turn it off to stop at `deliveredLabel`. */
  leaveOnRead?: boolean;
  /** Milliseconds the last label stays up before the button is ready again. */
  resetAfter?: number;
  /** Fired on click, as the plane takes off. */
  onSend?: () => void;
}

type Phase = "idle" | "sending" | "delivered" | "seen" | "typing" | "ghosted";

const STORY: Partial<Record<Phase, { next: Phase; after: number }>> = {
  sending: { next: "delivered", after: 620 },
  delivered: { next: "seen", after: 1000 },
  seen: { next: "typing", after: 900 },
  typing: { next: "ghosted", after: 1900 },
};

const PLANE_STATES = {
  idle: {
    x: 0,
    y: 0,
    rotate: 0,
    scale: [0.4, 1],
    opacity: 1,
    transition: { duration: 0.25, x: { duration: 0 }, y: { duration: 0 }, rotate: { duration: 0 } },
  },
  gone: {
    x: [0, -7, 58, 104],
    y: [0, 5, -26, -62],
    rotate: [0, 10, 14, -6],
    scale: [1, 0.9, 1.1, 0.7],
    opacity: [1, 1, 1, 0],
    transition: { duration: 0.62, times: [0, 0.28, 0.66, 1], ease: "easeInOut" as const },
  },
};

/** Two ticks. They turn blue when the message has been read. */
function Ticks({ read }: { read: boolean }) {
  return (
    <svg
      aria-hidden
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={2.4}
      strokeLinecap="round"
      strokeLinejoin="round"
      className={cn("size-4.5 transition-colors duration-300", read ? "text-[#8be9ff]" : "text-white/75")}
    >
      <path d="m2 12.5 5 5L17 7" />
      <path d="m12.5 16.8.8.7L23 7.5" />
    </svg>
  );
}

export const SendButton = React.forwardRef<HTMLButtonElement, SendButtonProps>(
  (
    {
      children,
      label = "Send",
      deliveredLabel = "Delivered",
      seenLabel = "Seen",
      ghostedLabel = "Left on read",
      leaveOnRead = true,
      resetAfter = 2000,
      onSend,
      onClick,
      className,
      disabled,
      type = "button",
      ...props
    },
    ref,
  ) => {
    const [phase, setPhase] = React.useState<Phase>("idle");

    React.useEffect(() => {
      if (phase === "idle") return;
      const last = phase === "ghosted" || (phase === "delivered" && !leaveOnRead);
      const step = last ? { next: "idle" as const, after: resetAfter } : STORY[phase];
      if (!step) return;
      const timer = window.setTimeout(() => setPhase(step.next), step.after);
      return () => window.clearTimeout(timer);
    }, [leaveOnRead, phase, resetAfter]);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      // One message at a time.
      if (disabled || phase !== "idle") return;
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (event.defaultPrevented) return;
      onSend?.();
      setPhase("sending");
    };

    const replies: [Phase, React.ReactNode][] = [
      ["delivered", deliveredLabel],
      ["seen", seenLabel],
      ["ghosted", ghostedLabel],
    ];

    return (
      <MotionConfig reducedMotion="user">
        <Button
          ref={ref}
          type={type}
          disabled={disabled}
          aria-disabled={phase !== "idle" || undefined}
          data-phase={phase}
          onClick={handleClick}
          className={cn(
            "relative inline-flex h-9 cursor-pointer items-center justify-center rounded-full bg-[#0069d9] px-4 text-sm font-medium whitespace-nowrap text-white outline-none select-none",
            "transition-[background-color,scale] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)] hover:bg-[#005fc4]",
            "active:scale-[0.97] active:duration-100 active:ease-out motion-reduce:active:scale-100",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
            phase !== "idle" && "cursor-default",
            // The color goes out of it too.
            phase === "ghosted" && "bg-neutral-600 hover:bg-neutral-600",
            className,
          )}
          {...props}
        >
          {/* Every state shares one cell, so the width never changes. */}
          <span className="grid place-items-center">
            <span aria-hidden={phase !== "idle"} className="inline-flex items-center gap-2 [grid-area:1/1]">
              {/* Lucide's send icon, ISC License. */}
              <motion.svg
                aria-hidden
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth={2}
                strokeLinecap="round"
                strokeLinejoin="round"
                className="relative z-10 size-4 overflow-visible"
                variants={PLANE_STATES}
                initial={false}
                animate={phase === "idle" ? "idle" : "gone"}
              >
                {/* Filled in the button's own blue, so it still shows up over the page. */}
                <path
                  d="M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11z"
                  fill="#0069d9"
                  stroke="#0069d9"
                  strokeWidth={5}
                  className={phase === "idle" ? "opacity-0" : ""}
                />
                <path d="M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11z" />
                <path d="m21.854 2.147-10.94 10.939" />
              </motion.svg>
              <motion.span
                initial={false}
                animate={{ opacity: phase === "idle" ? 1 : 0 }}
                transition={{ duration: 0.15 }}
              >
                {children ?? label}
              </motion.span>
            </span>

            {replies.map(([key, text]) => (
              <motion.span
                key={key}
                aria-hidden={phase !== key}
                className="inline-flex items-center gap-1.5 [grid-area:1/1]"
                initial={false}
                animate={phase === key ? { opacity: 1, y: 0 } : { opacity: 0, y: 6 }}
                transition={{ duration: phase === key ? 0.2 : 0.1, ease: "easeOut" }}
              >
                <Ticks read={phase !== "delivered"} />
                {text}
              </motion.span>
            ))}

            {phase === "typing" ? (
              <span aria-hidden className="inline-flex items-center gap-1 [grid-area:1/1]">
                {[0, 1, 2].map((dot) => (
                  <motion.span
                    key={dot}
                    className="size-1.5 rounded-full bg-white"
                    initial={{ opacity: 0.35, y: 0 }}
                    animate={{ opacity: [0.35, 1, 0.35], y: [0, -3, 0] }}
                    transition={{ duration: 0.7, repeat: Infinity, delay: dot * 0.14, ease: "easeInOut" }}
                  />
                ))}
              </span>
            ) : null}
          </span>
          <span role="status" className="sr-only">
            {phase === "delivered" ? deliveredLabel : ""}
          </span>
        </Button>
      </MotionConfig>
    );
  },
);

SendButton.displayName = "SendButton";

export default SendButton;
