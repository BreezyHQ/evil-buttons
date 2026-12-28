"use client";

import { GlitchButton } from "@/components/evil-buttons/glitch-button";
import { useThemedDialKit } from "../use-themed-dial-kit";
import { LiveProps } from "../live-props";

export default function GlitchButtonPreview() {
  const p = useThemedDialKit(
    "GlitchButton",
    (isDark) => ({
      label: "Launch",
      glitchInterval: [3500, 500, 8000],
      glitchDuration: [450, 100, 1000],
      channelA: isDark ? "#ef4444" : "#dc2626",
      channelB: isDark ? "#22d3ee" : "#0891b2",
      intensity: [1, 0, 3, 0.1],
      trigger: {
        type: "select",
        options: ["auto", "hover", "always"],
        default: "hover",
      },
      scanlines: true,
    }),
    { id: "glitch-button" },
  );

  return (
    <LiveProps>
      <GlitchButton
        glitchInterval={p.glitchInterval}
        glitchDuration={p.glitchDuration}
        colors={[p.channelA, p.channelB]}
        intensity={p.intensity}
        trigger={p.trigger as "auto" | "hover" | "always"}
        scanlines={p.scanlines}
      >
        {p.label}
      </GlitchButton>
    </LiveProps>
  );
}
