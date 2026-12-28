"use client";

import { useDialKit } from "dialkit";
import type { RealisticSwitchSize, RealisticSwitchTone } from "@/components/evil-buttons/realistic-switch";
import { RealisticSwitch } from "@/components/evil-buttons/realistic-switch";
import { LiveProps } from "../live-props";

export default function RealisticSwitchPreview() {
  const p = useDialKit(
    "RealisticSwitch",
    {
      color: { type: "color", default: "#e1261c" },
      markColor: { type: "color", default: "#ffffff" },
      tone: { type: "select", options: ["auto", "light", "dark"], default: "auto" },
      illuminated: true,
      sound: true,
      defaultChecked: false,
      size: { type: "select", options: ["sm", "default", "lg"], default: "lg" },
    },
    { id: "realistic-switch" },
  );

  return (
    <LiveProps>
      <RealisticSwitch
        color={p.color}
        markColor={p.markColor}
        tone={p.tone as RealisticSwitchTone}
        illuminated={p.illuminated}
        sound={p.sound}
        defaultChecked={p.defaultChecked}
        size={p.size as RealisticSwitchSize}
      />
    </LiveProps>
  );
}
