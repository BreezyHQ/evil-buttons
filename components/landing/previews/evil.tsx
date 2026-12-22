"use client";

import { useDialKit } from "dialkit";
import { MimicButton } from "@/components/evil-buttons/mimic-button";
import { VoodooButton } from "@/components/evil-buttons/voodoo-button";
import { PossessedButton } from "@/components/evil-buttons/possessed-button";
import { BlackHoleButton } from "@/components/evil-buttons/black-hole-button";
import { LiveProps } from "./live-props";
import { fromFolder, listFolder } from "./theme";

export function MimicButtonPreview() {
  const p = useDialKit(
    "MimicButton",
    { label: "Just a button", fedLabel: "Delicious", resetAfter: [1600, 0, 5000] },
    { id: "mimic-button" },
  );

  return (
    <LiveProps>
      <MimicButton label={p.label} fedLabel={p.fedLabel} resetAfter={p.resetAfter} />
    </LiveProps>
  );
}

export function VoodooButtonPreview() {
  const p = useDialKit(
    "VoodooButton",
    {
      cursedLabel: "Cursed",
      resetAfter: [1800, 500, 5000],
      labels: listFolder(["Stick a pin in it", "Ow.", "Please stop."]),
    },
    { id: "voodoo-button" },
  );

  return (
    <LiveProps>
      <VoodooButton labels={fromFolder(p.labels)} cursedLabel={p.cursedLabel} resetAfter={p.resetAfter} />
    </LiveProps>
  );
}

export function PossessedButtonPreview() {
  const p = useDialKit(
    "PossessedButton",
    { label: "Perfectly normal", holdFor: [1100, 300, 5000] },
    { id: "possessed-button" },
  );

  return (
    <LiveProps>
      <PossessedButton label={p.label} holdFor={p.holdFor} />
    </LiveProps>
  );
}

export function BlackHoleButtonPreview() {
  const p = useDialKit(
    "BlackHoleButton",
    { label: "Delete forever", goneLabel: "Gone", resetAfter: [1500, 300, 5000] },
    { id: "black-hole-button" },
  );

  return (
    <LiveProps>
      <BlackHoleButton label={p.label} goneLabel={p.goneLabel} resetAfter={p.resetAfter} />
    </LiveProps>
  );
}
