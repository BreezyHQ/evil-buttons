"use client";

import { useDialKit } from "dialkit";
import { HighlightButton } from "@/components/evil-buttons/highlight-button";
import { LiveProps } from "../live-props";

export default function HighlightButtonPreview() {
  const p = useDialKit(
    "HighlightButton",
    {
      label: "Send",
      variant: {
        type: "select",
        options: ["default", "secondary", "outline"],
        default: "default",
      },
      highlightSize: [90, 30, 200],
      // Off = the component's currentColor-derived defaults.
      customColors: false,
      highlightColor: { type: "color", default: "#a3a3a3" },
      borderColor: { type: "color", default: "#e5e5e5" },
    },
    { id: "highlight-button-v3" },
  );

  return (
    <LiveProps>
      <HighlightButton
        variant={p.variant as "default" | "secondary" | "outline"}
        highlightSize={p.highlightSize}
        highlightColor={p.customColors ? p.highlightColor : undefined}
        borderColor={p.customColors ? p.borderColor : undefined}
      >
        {p.label}
      </HighlightButton>
    </LiveProps>
  );
}
