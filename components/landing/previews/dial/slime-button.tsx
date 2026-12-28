"use client";

import { useDialKit } from "dialkit";
import { SlimeButton } from "@/components/evil-buttons/slime-button";
import { LiveProps } from "../live-props";

export default function SlimeButtonPreview() {
  const p = useDialKit(
    "SlimeButton",
    { label: "Touch it", color: "#7ed321" },
    { id: "slime-button" },
  );

  return (
    <LiveProps>
      <SlimeButton label={p.label} color={p.color} />
    </LiveProps>
  );
}
