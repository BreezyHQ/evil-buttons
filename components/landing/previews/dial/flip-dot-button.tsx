"use client";

import { useDialKit } from "dialkit";
import { FlipDotButton } from "@/components/evil-buttons/flip-dot-button";
import { LiveProps } from "../live-props";

export default function FlipDotButtonPreview() {
  const p = useDialKit(
    "FlipDotButton",
    { label: "Don't", pressedLabel: "\u2620boo\u2620", dotSize: [4, 3, 7, 1], holdFor: [1500, 300, 5000] },
    { id: "flip-dot-button" },
  );

  return (
    <LiveProps>
      <FlipDotButton label={p.label} pressedLabel={p.pressedLabel} dotSize={p.dotSize} holdFor={p.holdFor} />
    </LiveProps>
  );
}
