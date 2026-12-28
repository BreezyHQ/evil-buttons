"use client";

import { FrameButton } from "@/components/evil-buttons/frame-button";
import { useThemedDialKit } from "../use-themed-dial-kit";
import { LiveProps } from "../live-props";

export default function FrameButtonPreview() {
  const p = useThemedDialKit(
    "FrameButton",
    () => ({
      label: "Deploy",
      variant: {
        type: "select",
        options: ["default", "secondary", "outline"],
        default: "default",
      },
      glow: false,
      size: [14, 6, 32],
      offset: [6, 0, 20, 0.5],
      hoverOffset: [5, 0, 20, 0.5],
    }),
    { id: "frame-button" },
  );

  return (
    <LiveProps>
      <FrameButton
        variant={p.variant as "default" | "secondary" | "outline"}
        glow={p.glow}
        size={p.size}
        offset={p.offset}
        hoverOffset={p.hoverOffset}
      >
        {p.label}
      </FrameButton>
    </LiveProps>
  );
}
