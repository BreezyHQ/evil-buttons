"use client";

import { RevealButton } from "@/components/evil-buttons/reveal-button";

export default function StaticRevealButtonPreview() {
  return (
    <RevealButton
      label="Reveal"
      hiddenLabel="Hidden"
      maskedValue="•••• •••• ••••"
      secret="sk_live_••••_9xQ4"
      revealMode="hold"
    />
  );
}
