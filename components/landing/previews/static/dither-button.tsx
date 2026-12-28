"use client";

import { useIsDarkMode } from "@/hooks/use-app-theme";
import DitherButton from "@/components/evil-buttons/dither-button";

export default function StaticDitherButtonPreview() {
  const isDark = useIsDarkMode();

  return (
    <DitherButton
      ditherColor={isDark ? "#a3a3a3" : "#737373"}
      ditherOpacity={1}
      ditherSize={4}
    >
      Run It
    </DitherButton>
  );
}
