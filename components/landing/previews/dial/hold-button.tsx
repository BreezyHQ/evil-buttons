"use client";

import { useDialKit } from "dialkit";
import { HoldButton } from "@/components/evil-buttons/hold-button";
import { LiveProps } from "../live-props";

export default function HoldButtonPreview() {
  const p = useDialKit(
    "HoldButton",
    {
      label: "Hold to delete",
      holdingLabel: "Keep holding…",
      successLabel: "Deleted",
      duration: [1500, 500, 5000],
      resetAfter: [1400, 0, 5000],
    },
    { id: "hold-button" },
  );

  return (
    <LiveProps>
      <HoldButton
        label={p.label}
        holdingLabel={p.holdingLabel}
        successLabel={p.successLabel}
        duration={p.duration}
        resetAfter={p.resetAfter}
      />
    </LiveProps>
  );
}
