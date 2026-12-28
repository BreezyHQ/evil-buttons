"use client";

import { useDialKit } from "dialkit";
import ShinyButton from "@/components/evil-buttons/shiny-button";
import { LiveProps } from "../live-props";

export default function ShinyButtonPreview() {
  const p = useDialKit(
    "ShinyButton",
    { label: "Search", shineDuration: [650, 200, 2000] },
    { id: "shiny-button" },
  );

  return (
    <LiveProps>
      <ShinyButton shineDuration={p.shineDuration}>{p.label}</ShinyButton>
    </LiveProps>
  );
}
