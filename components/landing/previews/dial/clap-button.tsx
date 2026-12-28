"use client";

import { useDialKit } from "dialkit";
import { ClapButton } from "@/components/evil-buttons/clap-button";
import { LiveProps } from "../live-props";

export default function ClapButtonPreview() {
  const p = useDialKit(
    "ClapButton",
    { count: [1312, 0, 99999, 1], max: [20, 1, 50, 1], soreLabel: "Ow." },
    { id: "clap-button" },
  );

  return (
    <LiveProps>
      <ClapButton count={Math.round(p.count)} max={Math.round(p.max)} soreLabel={p.soreLabel} />
    </LiveProps>
  );
}
