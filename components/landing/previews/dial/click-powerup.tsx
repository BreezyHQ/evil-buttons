"use client";

import { useDialKit } from "dialkit";
import { ClickPowerUp } from "@/components/evil-buttons/click-powerup";
import { LiveProps } from "../live-props";

export default function ClickPowerUpPreview() {
  const p = useDialKit(
    "ClickPowerUp",
    {
      label: "Doom",
      tapDuration: [500, 200, 2000],
      accentColor: { type: "color", default: "#2CD4BD" },
    },
    { id: "click-powerup" },
  );

  return (
    <LiveProps>
      <ClickPowerUp tapDuration={p.tapDuration} accentColor={p.accentColor}>
        {p.label}
      </ClickPowerUp>
    </LiveProps>
  );
}
