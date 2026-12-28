"use client";

import { useDialKit } from "dialkit";
import { fromFolder, listFolder } from "../theme";
import { CooldownButton } from "@/components/evil-buttons/cooldown-button";
import { LiveProps } from "../live-props";

export default function CooldownButtonPreview() {
  const p = useDialKit(
    "CooldownButton",
    {
      label: "Send it",
      cooldown: [3000, 1000, 10000],
      showCountdown: true,
      taunts: listFolder([
        "Patience.",
        "Again? Wait.",
        "Not so fast.",
        "Cool it.",
        "Hold your horses.",
      ]),
    },
    { id: "cooldown-button" },
  );

  return (
    <LiveProps>
      <CooldownButton
        label={p.label}
        cooldown={p.cooldown}
        showCountdown={p.showCountdown}
        taunts={fromFolder(p.taunts)}
      />
    </LiveProps>
  );
}
