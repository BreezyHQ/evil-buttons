"use client";

import { useDialKit } from "dialkit";
import { RansomButton } from "@/components/evil-buttons/ransom-button";
import { LiveProps } from "../live-props";

export default function RansomButtonPreview() {
  const p = useDialKit(
    "RansomButton",
    { label: "Pay up" },
    { id: "ransom-button" },
  );

  return (
    <LiveProps>
      <RansomButton label={p.label} />
    </LiveProps>
  );
}
