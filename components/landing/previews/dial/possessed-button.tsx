"use client";

import { useDialKit } from "dialkit";
import { PossessedButton } from "@/components/evil-buttons/possessed-button";
import { LiveProps } from "../live-props";

export default function PossessedButtonPreview() {
  const p = useDialKit(
    "PossessedButton",
    { label: "Perfectly normal", holdFor: [1100, 300, 5000] },
    { id: "possessed-button" },
  );

  return (
    <LiveProps>
      <PossessedButton label={p.label} holdFor={p.holdFor} />
    </LiveProps>
  );
}
