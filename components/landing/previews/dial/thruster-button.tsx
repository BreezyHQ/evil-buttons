"use client";

import { useDialKit } from "dialkit";
import ThrusterButton from "@/components/evil-buttons/thruster-button";
import { LiveProps } from "../live-props";

export default function ThrusterButtonPreview() {
  const p = useDialKit(
    "ThrusterButton",
    {
      label: "Liftoff",
      thrust: [3200, 400, 8000],
      tilt: [10, 0, 30],
    },
    { id: "thruster-button" },
  );

  return (
    <LiveProps>
      <ThrusterButton thrust={p.thrust} tilt={p.tilt}>
        {p.label}
      </ThrusterButton>
    </LiveProps>
  );
}
