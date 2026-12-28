"use client";

import ThrusterButton from "@/components/evil-buttons/thruster-button";

export default function StaticThrusterButtonPreview() {
  // The card scales its preview, so give the craft a fixed-size playground.
  return (
    <div className="relative h-60 w-88">
      <ThrusterButton>Liftoff</ThrusterButton>
    </div>
  );
}
