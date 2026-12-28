"use client";

import { useDialKit } from "dialkit";
import { RevealButton } from "@/components/evil-buttons/reveal-button";
import { LiveProps } from "../live-props";

export default function RevealButtonPreview() {
  const p = useDialKit(
    "RevealButton",
    {
      label: "Reveal",
      hiddenLabel: "Hidden",
      maskedValue: "•••• •••• ••••",
      secret: "sk_live_••••_9xQ4",
      revealMode: {
        type: "select",
        options: ["hold", "toggle"],
        default: "hold",
      },
      variant: {
        type: "select",
        options: ["auto", "dark", "light"],
        default: "auto",
      },
    },
    { id: "reveal-button" },
  );

  return (
    <LiveProps>
      <RevealButton
        label={p.label}
        hiddenLabel={p.hiddenLabel}
        maskedValue={p.maskedValue}
        secret={p.secret}
        revealMode={p.revealMode as "hold" | "toggle"}
        variant={p.variant as "auto" | "dark" | "light"}
      />
    </LiveProps>
  );
}
