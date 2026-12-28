"use client";

import { ConfettiButton } from "@/components/evil-buttons/confetti-button";
import { colorFolder, fromFolder } from "../theme";
import { useThemedDialKit } from "../use-themed-dial-kit";
import { LiveProps } from "../live-props";

export default function ConfettiButtonPreview() {
  const p = useThemedDialKit(
    "ConfettiButton",
    () => ({
      label: "Celebrate",
      particleCount: [80, 20, 300],
      spread: [64, 20, 180],
      startVelocity: [32, 10, 80],
      icon: true,
      colors: colorFolder([
        "#fafafa",
        "#d4d4d4",
        "#a3a3a3",
        "#93c5fd",
        "#c4b5fd",
        "#fcd34d",
      ]),
    }),
    { id: "confetti-button" },
  );

  return (
    <LiveProps>
      <ConfettiButton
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
