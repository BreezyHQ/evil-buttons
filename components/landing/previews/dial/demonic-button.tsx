"use client";

import { useDialKit } from "dialkit";
import { DemonicButton } from "@/components/evil-buttons/demonic-button";
import { LiveProps } from "../live-props";

export default function DemonicButtonPreview() {
  const p = useDialKit(
    "DemonicButton",
    { label: "Corrupt the World", holdDuration: [2200, 500, 6000] },
    { id: "demonic-button" },
  );

  return (
    <LiveProps>
      <DemonicButton label={p.label} holdDuration={p.holdDuration} />
    </LiveProps>
  );
}
