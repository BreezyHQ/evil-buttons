"use client";

import { useDialKit } from "dialkit";
import { MinecraftButton } from "@/components/evil-buttons/minecraft-button";
import { LiveProps } from "../live-props";

export default function MinecraftButtonPreview() {
  const p = useDialKit(
    "MinecraftButton",
    {
      label: "Singleplayer",
      tapsPerStage: [5, 1, 10],
      stages: [4, 2, 8],
      sound: true,
    },
    { id: "minecraft-button" },
  );

  return (
    <LiveProps>
      <MinecraftButton
        tapsPerStage={p.tapsPerStage}
        stages={p.stages}
        sound={p.sound}
      >
        {p.label}
      </MinecraftButton>
    </LiveProps>
  );
}
