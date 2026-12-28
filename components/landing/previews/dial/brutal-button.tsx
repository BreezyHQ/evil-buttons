"use client";

import { BrutalButton } from "@/components/evil-buttons/brutal-button";
import { themeColors } from "../theme";
import { useThemedDialKit } from "../use-themed-dial-kit";
import { LiveProps } from "../live-props";

export default function BrutalButtonPreview() {
  const p = useThemedDialKit(
    "BrutalButton",
    (isDark) => {
      const colors = isDark ? themeColors.dark : themeColors.light;
      return {
        label: "Click Me",
        color: colors.background,
        textColor: colors.foreground,
        borderColor: colors.foreground,
        shadowColor: colors.foreground,
        hasBorder: true,
        hasShadow: true,
        radius: [0, 0, 24],
      };
    },
    { id: "brutal-button-v2" },
  );

  return (
    <LiveProps>
      <BrutalButton
        color={p.color}
        textColor={p.textColor}
        borderColor={p.borderColor}
        shadowColor={p.shadowColor}
        hasBorder={p.hasBorder}
        hasShadow={p.hasShadow}
        radius={p.radius}
      >
        {p.label}
      </BrutalButton>
    </LiveProps>
  );
}
