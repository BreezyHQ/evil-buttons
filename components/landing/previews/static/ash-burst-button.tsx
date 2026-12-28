"use client";

import { AshBurstButton } from "@/components/evil-buttons/ash-burst-button";

export default function StaticAshBurstButtonPreview() {
  return (
    <AshBurstButton
      label="Delete"
      particleCount={80}
      spread={110}
      startVelocity={42}
    />
  );
}
