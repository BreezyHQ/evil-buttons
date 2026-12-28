"use client";

import { useDialKit } from "dialkit";
import { NeonButton } from "@/components/evil-buttons/neon-button";
import { LiveProps } from "../live-props";

export default function NeonButtonPreview() {
  const p = useDialKit(
    "NeonButton",
    { label: "HELLO", color: "#ff2d55" },
    { id: "neon-button" },
  );

  return (
    <LiveProps>
      <NeonButton label={p.label} color={p.color} />
    </LiveProps>
  );
}
