"use client";

import { useIsDarkMode } from "@/hooks/use-app-theme";
import { BrutalButton } from "@/components/evil-buttons/brutal-button";
import { themeColors } from "../theme";

export default function StaticBrutalButtonPreview() {
  const isDark = useIsDarkMode();
  const colors = isDark ? themeColors.dark : themeColors.light;

  return (
    <BrutalButton
      color={colors.background}
      textColor={colors.foreground}
      borderColor={colors.foreground}
      shadowColor={colors.foreground}
      hasBorder
      hasShadow
      radius={0}
    >
      Click Me
    </BrutalButton>
  );
}
