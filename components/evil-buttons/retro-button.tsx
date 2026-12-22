"use client";

import * as React from "react";
import { motion, MotionConfig } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface RetroButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  /** Label used when no children are provided. */
  label?: React.ReactNode;
  /** Label while it hangs. */
  hungLabel?: React.ReactNode;
  /** Label on the blue screen. */
  crashLabel?: React.ReactNode;
  /** Let it hang and crash after a click. Turn it off for a plain old button. */
  crashes?: boolean;
  /** Fired on click, before it hangs. */
  onRun?: () => void;
}

type Phase = "idle" | "hung" | "crashed" | "booting";

const NEXT: Record<Exclude<Phase, "idle">, { next: Phase; after: number }> = {
  hung: { next: "crashed", after: 1300 },
  crashed: { next: "booting", after: 1500 },
  booting: { next: "idle", after: 900 },
};

/** The four-line bevel: light from the top left, always. */
const RAISED =
  "shadow-[inset_-1px_-1px_#0a0a0a,inset_1px_1px_#fff,inset_-2px_-2px_#808080,inset_2px_2px_#dfdfdf]";
const SUNKEN =
  "active:shadow-[inset_1px_1px_#0a0a0a,inset_-1px_-1px_#fff,inset_2px_2px_#808080,inset_-2px_-2px_#dfdfdf]";

/** An hourglass on a 13 by 16 grid: one string per row, "#" for ink and "o" for sand. */
const HOURGLASS = [
  "#############", " #         # ", " #         # ", " # ooooooo # ", " #  ooooo  # ", "  #  ooo  #  ",
  "   #  o  #   ", "    # o #    ", "    #   #    ", "   #  o  #   ", "  #   o   #  ", " #    o    # ",
  " #   ooo   # ", " # ooooooo # ", " #ooooooooo# ", "#############",
];

function Hourglass() {
  return (
    <motion.svg
      viewBox="0 0 13 16"
      shapeRendering="crispEdges"
      className="h-4 w-3.25 flex-none"
      initial={{ rotate: 0 }}
      animate={{ rotate: [0, 0, 180, 180] }}
      transition={{ duration: 0.65, times: [0, 0.6, 0.85, 1], repeat: Infinity }}
    >
      <path d="M2 1h9v4L8 8l3 3v4H2v-4l3-3-3-3Z" fill="#fff" />
      {HOURGLASS.flatMap((row, y) =>
        Array.from(row, (cell, x) =>
          cell === " " ? null : (
            <rect key={`${x} ${y}`} x={x} y={y} width="1" height="1" fill={cell === "#" ? "#000" : "#008080"} />
          ),
        ),
      )}
    </motion.svg>
  );
}

export const RetroButton = React.forwardRef<HTMLButtonElement, RetroButtonProps>(
  (
    {
      children,
      label = "Shut down...",
      hungLabel = "Not responding",
      crashLabel = "Fatal exception 0E",
      crashes = true,
      onRun,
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
      const { next, after } = NEXT[phase];
      const timer = window.setTimeout(() => setPhase(next), after);
      return () => window.clearTimeout(timer);
    }, [phase]);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      if (disabled || phase !== "idle") return;
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (event.defaultPrevented) return;
      onRun?.();
      if (crashes) setPhase("hung");
    };

    const idle = phase === "idle";
    const labels: [Phase, React.ReactNode][] = [
      ["idle", children ?? label],
      ["hung", hungLabel],
      ["crashed", crashLabel],
    ];

    return (
      <MotionConfig reducedMotion="user">
        <Button
          ref={ref}
          type={type}
          disabled={disabled}
          aria-disabled={!idle || undefined}
          data-phase={phase}
          onClick={handleClick}
          className={cn(
            "group/retro relative inline-flex h-9 cursor-default items-center justify-center rounded-none px-6 whitespace-nowrap outline-none select-none",
            "bg-[#c0c0c0] font-[Tahoma,'MS_Sans_Serif',Geneva,Verdana,sans-serif] text-[13px] text-black [font-smooth:never]",
            RAISED,
            idle && !disabled && SUNKEN,
            phase === "hung" && "cursor-wait",
            "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed",
            className,
          )}
          {...props}
        >
          {/* The dotted box that says "Enter presses this one". */}
          <span
            aria-hidden
            className="absolute inset-1 border border-dotted border-black opacity-0 group-focus/retro:opacity-100"
          />

          {/* Every label shares one cell, so the width never changes. */}
          <span
            className={cn(
              "grid place-items-center",
              idle && !disabled && "group-active/retro:translate-x-px group-active/retro:translate-y-px",
              // Greyed out the old way: grey ink with a white edge.
              disabled && "text-[#808080] [text-shadow:1px_1px_#fff]",
            )}
          >
            {labels.map(([key, text]) => (
              <span
                key={key}
                aria-hidden={phase !== key}
                className={cn(
                  "inline-flex items-center gap-2 [grid-area:1/1]",
                  phase !== key && "invisible",
                  key === "crashed" && "opacity-0",
                )}
              >
                {key === "hung" && phase === "hung" ? <Hourglass /> : null}
                {key === "hung" && phase !== "hung" ? <span className="w-3.25" /> : null}
                {text}
              </span>
            ))}
          </span>

          {/* A window that has stopped painting goes pale. */}
          {phase === "hung" ? (
            <motion.span
              aria-hidden
              className="absolute inset-0 bg-white/45"
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              transition={{ duration: 0.3, delay: 0.35 }}
            />
          ) : null}
          {phase === "crashed" ? (
            <span
              aria-hidden
              className="absolute inset-0 grid place-items-center bg-[#0000aa] font-['Lucida_Console','Courier_New',monospace] text-[12px] font-bold text-white"
            >
              <span>
                {crashLabel}
                <motion.span
                  initial={{ opacity: 1 }}
                  animate={{ opacity: [1, 1, 0, 0] }}
                  transition={{ duration: 0.7, times: [0, 0.5, 0.5, 1], repeat: Infinity }}
                >
                  _
                </motion.span>
              </span>
            </span>
          ) : null}
          {/* Back from the dead, one block at a time. */}
          {phase === "booting" ? (
            <span aria-hidden className="absolute inset-0 grid place-items-center bg-black">
              <span className="flex gap-0.5 border border-[#808080] p-0.5">
                {Array.from({ length: 10 }, (_, i) => (
                  <motion.span
                    key={i}
                    className="h-2 w-1.5 bg-[#4f86c6]"
                    initial={{ opacity: 0 }}
                    animate={{ opacity: 1 }}
                    transition={{ duration: 0, delay: i * 0.075 }}
                  />
                ))}
              </span>
            </span>
          ) : null}
        </Button>
      </MotionConfig>
    );
  },
);

RetroButton.displayName = "RetroButton";

export default RetroButton;
