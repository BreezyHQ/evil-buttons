"use client";

import DitherButton from "@/components/evil-buttons/dither-button";
import { useThemedDialKit } from "../use-themed-dial-kit";
import { LiveProps } from "../live-props";

export default function DitherButtonPreview() {
  const p = useThemedDialKit(
    "DitherButton",
    (isDark) => ({
      label: "Run It",
      ditherColor: isDark ? "#a3a3a3" : "#737373",
      ditherOpacity: [1, 0, 1, 0.01],
      ditherSize: [4, 1, 32],
    }),
    { id: "dither-button" },
  );

  return (
    <LiveProps>
      <DitherButton
        ditherColor={p.ditherColor}
        ditherOpacity={p.ditherOpacity}
        ditherSize={p.ditherSize}
      >
        {p.label}
      </DitherButton>
    </LiveProps>
  );
}
