"use client";

import { useDialKit } from "dialkit";
import MinimalButton from "@/components/evil-buttons/minimal";
import { LiveProps } from "../live-props";

export default function MinimalButtonPreview() {
  const p = useDialKit(
    "MinimalButton",
    { label: "Apply", arrow: true },
    { id: "minimal" },
  );

  return (
    <LiveProps>
      <MinimalButton arrow={p.arrow}>{p.label}</MinimalButton>
    </LiveProps>
  );
}
