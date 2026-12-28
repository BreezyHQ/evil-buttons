"use client";

import { useDialKit } from "dialkit";
import { GetButton } from "@/components/evil-buttons/get-button";
import { LiveProps } from "../live-props";

export default function GetButtonPreview() {
  const p = useDialKit(
    "GetButton",
    { label: "GET", openLabel: "OPEN", duration: [3200, 800, 8000], resetAfter: [2500, 500, 8000] },
    { id: "get-button" },
  );

  return (
    <LiveProps>
      <GetButton
        label={p.label}
        openLabel={p.openLabel}
        duration={p.duration}
        resetAfter={p.resetAfter}
      />
    </LiveProps>
  );
}
