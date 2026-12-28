"use client";

import { useIsDarkMode } from "@/hooks/use-app-theme";
import { GlitchButton } from "@/components/evil-buttons/glitch-button";

export default function StaticGlitchButtonPreview() {
  const isDark = useIsDarkMode();

  return (
    <GlitchButton
      glitchInterval={3500}
      glitchDuration={450}
      colors={[isDark ? "#ef4444" : "#dc2626", isDark ? "#22d3ee" : "#0891b2"]}
      intensity={1}
      trigger="hover"
      scanlines
    >
      Launch
    </GlitchButton>
  );
}
