"use client";

import { AshBurstButton } from "@/components/evil-buttons/ash-burst-button";
import { colorFolder, fromFolder } from "../theme";
import { useThemedDialKit } from "../use-themed-dial-kit";
import { LiveProps } from "../live-props";

export default function AshBurstButtonPreview() {
  const p = useThemedDialKit(
    "AshBurstButton",
    () => ({
      label: "Delete",
      particleCount: [80, 24, 180],
      spread: [110, 50, 180],
      startVelocity: [42, 20, 90],
      icon: true,
      colors: colorFolder([
        "#171717",
        "#262626",
        "#404040",
        "#525252",
        "#737373",
        "#a3a3a3",
        "#b91c1c",
        "#f97316",
      ]),
    }),
    { id: "ash-burst-button" },
  );

  return (
    <LiveProps>
      <AshBurstButton
        label={p.label}
        particleCount={p.particleCount}
        spread={p.spread}
        startVelocity={p.startVelocity}
        icon={p.icon}
        colors={fromFolder(p.colors)}
      />
    </LiveProps>
  );
}
