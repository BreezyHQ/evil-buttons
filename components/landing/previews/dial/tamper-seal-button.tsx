"use client";

import { useDialKit } from "dialkit";
import { TamperSealButton } from "@/components/evil-buttons/tamper-seal-button";
import { LiveProps } from "../live-props";

export default function TamperSealButtonPreview() {
  const p = useDialKit(
    "TamperSealButton",
    {
      label: "Delete project",
      sealLabel: "Peel to unlock",
      tearThreshold: [0.4, 0.2, 0.75, 0.05],
      resealAfter: [1600, 0, 5000],
    },
    { id: "tamper-seal-button" },
  );

  return (
    <LiveProps>
      <TamperSealButton
        sealLabel={p.sealLabel}
        tearThreshold={p.tearThreshold}
        resealAfter={p.resealAfter}
      >
        {p.label}
      </TamperSealButton>
    </LiveProps>
  );
}
