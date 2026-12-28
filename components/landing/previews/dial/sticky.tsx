"use client";

import { useDialKit } from "dialkit";
import StickyButton from "@/components/evil-buttons/sticky";
import { LiveProps } from "../live-props";

export default function StickyButtonPreview() {
  const p = useDialKit(
    "StickyButton",
    {
      label: "Try to Click",
      radius: [120, 0, 300],
      strength: [0.45, 0, 1],
      parallax: [0.35, 0, 1],
      tilt: [8, 0, 20],
    },
    { id: "sticky" },
  );

  return (
    <LiveProps>
      <StickyButton
        radius={p.radius}
        strength={p.strength}
        parallax={p.parallax}
        tilt={p.tilt}
      >
        {p.label}
      </StickyButton>
    </LiveProps>
  );
}
