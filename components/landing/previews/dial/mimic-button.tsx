"use client";

import { useDialKit } from "dialkit";
import { MimicButton } from "@/components/evil-buttons/mimic-button";
import { LiveProps } from "../live-props";

export default function MimicButtonPreview() {
  const p = useDialKit(
    "MimicButton",
    { label: "Just a button", fedLabel: "Delicious", resetAfter: [1600, 0, 5000] },
    { id: "mimic-button" },
  );

  return (
    <LiveProps>
      <MimicButton label={p.label} fedLabel={p.fedLabel} resetAfter={p.resetAfter} />
    </LiveProps>
  );
}
