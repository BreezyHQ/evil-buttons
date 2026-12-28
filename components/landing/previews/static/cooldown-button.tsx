"use client";

import { CooldownButton } from "@/components/evil-buttons/cooldown-button";

export default function StaticCooldownButtonPreview() {
  return (
    <CooldownButton label="Send it" cooldown={3000} showCountdown />
  );
}
