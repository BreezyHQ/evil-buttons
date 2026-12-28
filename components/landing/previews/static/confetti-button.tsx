"use client";

import { ConfettiButton } from "@/components/evil-buttons/confetti-button";

export default function StaticConfettiButtonPreview() {
  return (
    <ConfettiButton
      label="Celebrate"
      particleCount={80}
      spread={64}
      startVelocity={32}
    />
  );
}
