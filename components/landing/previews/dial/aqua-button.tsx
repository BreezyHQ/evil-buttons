"use client";

import { AquaButton } from "@/components/evil-buttons/aqua-button";
import { useThemedDialKit } from "../use-themed-dial-kit";
import { LiveProps } from "../live-props";

export default function AquaButtonPreview() {
  const p = useThemedDialKit(
    "AquaButton",
    () => ({
      label: "Deploy Doom",
      variant: {
        type: "select",
        options: ["primary", "secondary"],
        default: "primary",
      },
    }),
    { id: "aqua-button" },
  );

  return (
    <LiveProps>
      <AquaButton variant={p.variant as "primary" | "secondary"}>
        {p.label}
      </AquaButton>
    </LiveProps>
  );
}
