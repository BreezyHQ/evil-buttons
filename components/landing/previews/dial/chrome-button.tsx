"use client";

import { useDialKit } from "dialkit";
import ChromeButton, { type ChromeSize, type ChromeTone } from "@/components/evil-buttons/chrome-button";
import { DeferredWebGLPreview } from "../shared";
import { LiveProps } from "../live-props";

export default function ChromeButtonPreview() {
  const p = useDialKit(
    "ChromeButton",
    {
      label: "Continue",
      tone: {
        type: "select",
        options: ["auto", "dark", "light"],
        default: "auto",
      },
      size: { type: "select", options: ["default", "sm"], default: "default" },
      speed: [1, 0.2, 3],
      interactive: true,
    },
    { id: "chrome-button" },
  );

  return (
    <DeferredWebGLPreview label={p.label}>
      <LiveProps>
        <ChromeButton
          tone={p.tone as ChromeTone}
          size={p.size as ChromeSize}
          speed={p.speed}
          interactive={p.interactive}
        >
          {p.label}
        </ChromeButton>
      </LiveProps>
    </DeferredWebGLPreview>
  );
}
