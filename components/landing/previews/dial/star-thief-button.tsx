"use client";

import { useDialKit } from "dialkit";
import { StarThiefButton } from "@/components/evil-buttons/star-thief-button";
import { LiveProps } from "../live-props";

export default function StarThiefButtonPreview() {
  const p = useDialKit(
    "StarThiefButton",
    {
      label: "Star on GitHub",
      count: [4269, 0, 99999, 1],
    },
    { id: "star-thief-button" },
  );

  return (
    <LiveProps>
      <StarThiefButton label={p.label} count={Math.round(p.count)} />
    </LiveProps>
  );
}
