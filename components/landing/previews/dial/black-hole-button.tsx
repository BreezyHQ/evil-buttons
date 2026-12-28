"use client";

import { useDialKit } from "dialkit";
import { BlackHoleButton } from "@/components/evil-buttons/black-hole-button";
import { LiveProps } from "../live-props";

export default function BlackHoleButtonPreview() {
  const p = useDialKit(
    "BlackHoleButton",
    { label: "Delete forever", goneLabel: "Gone", resetAfter: [1500, 300, 5000] },
    { id: "black-hole-button" },
  );

  return (
    <LiveProps>
      <BlackHoleButton label={p.label} goneLabel={p.goneLabel} resetAfter={p.resetAfter} />
    </LiveProps>
  );
}
