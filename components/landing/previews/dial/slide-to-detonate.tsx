"use client";

import { useDialKit } from "dialkit";
import { SlideToDetonate } from "@/components/evil-buttons/slide-to-detonate";
import { LiveProps } from "../live-props";

export default function SlideToDetonatePreview() {
  const p = useDialKit(
    "SlideToDetonate",
    {
      label: "Slide to detonate",
      threshold: [0.9, 0.5, 1, 0.01],
      resistance: [0.35, 0, 1, 0.05],
      smoothness: [0.4, 0, 1, 0.05],
      variant: {
        type: "select",
        options: ["auto", "dark", "light"],
        default: "auto",
      },
      resetAfter: [1600, 0, 5000],
    },
    { id: "slide-to-detonate" },
  );

  return (
    <LiveProps>
      <SlideToDetonate
        label={p.label}
        threshold={p.threshold}
        resistance={p.resistance}
        smoothness={p.smoothness}
        variant={p.variant as "auto" | "dark" | "light"}
        resetAfter={p.resetAfter}
      />
    </LiveProps>
  );
}
