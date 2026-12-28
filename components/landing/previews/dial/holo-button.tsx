"use client";

import { useDialKit } from "dialkit";
import { HoloButton } from "@/components/evil-buttons/holo-button";
import { LiveProps } from "../live-props";

export default function HoloButtonPreview() {
  const p = useDialKit(
    "HoloButton",
    { label: "Authentic", tilt: [14, 0, 40, 1] },
    { id: "holo-button" },
  );

  return (
    <LiveProps>
      <HoloButton label={p.label} tilt={p.tilt} />
    </LiveProps>
  );
}
