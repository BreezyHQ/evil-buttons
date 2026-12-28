"use client";

import { useDialKit } from "dialkit";
import { RetroButton } from "@/components/evil-buttons/retro-button";
import { LiveProps } from "../live-props";

export default function RetroButtonPreview() {
  const p = useDialKit(
    "RetroButton",
    {
      label: "Shut down...",
      hungLabel: "Not responding",
      crashLabel: "Fatal exception 0E",
      crashes: true,
    },
    { id: "retro-button" },
  );

  return (
    <LiveProps>
      <RetroButton label={p.label} hungLabel={p.hungLabel} crashLabel={p.crashLabel} crashes={p.crashes} />
    </LiveProps>
  );
}
