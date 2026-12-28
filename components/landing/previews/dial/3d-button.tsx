"use client";

import { useDialKit } from "dialkit";
import { ThreeDButton } from "@/components/evil-buttons/3d-button";
import { LiveProps } from "../live-props";

export default function ThreeDButtonPreview() {
  const p = useDialKit(
    "ThreeDButton",
    { label: "Continue" },
    { id: "3d-button" },
  );

  return (
    <LiveProps>
      <ThreeDButton>{p.label}</ThreeDButton>
    </LiveProps>
  );
}
