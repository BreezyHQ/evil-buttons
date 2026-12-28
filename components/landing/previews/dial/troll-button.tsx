"use client";

import { useDialKit } from "dialkit";
import TrollButton from "@/components/evil-buttons/troll-button";
import { LiveProps } from "../live-props";

export default function TrollButtonPreview() {
  const p = useDialKit(
    "TrollButton",
    {
      label: "Click Me",
      surrenderLabel: "Fine, click me",
      giveUpAfter: [3500, 1000, 10000],
      fleeRadius: [56, 16, 160],
      range: [140, 40, 300],
      resetAfter: [1500, 0, 5000],
    },
    { id: "troll-button" },
  );

  return (
    <LiveProps>
      <TrollButton
        surrenderLabel={p.surrenderLabel}
        giveUpAfter={p.giveUpAfter}
        fleeRadius={p.fleeRadius}
        range={p.range}
        resetAfter={p.resetAfter}
      >
        {p.label}
      </TrollButton>
    </LiveProps>
  );
}
