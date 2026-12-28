"use client";

import { useDialKit } from "dialkit";
import { VoodooButton } from "@/components/evil-buttons/voodoo-button";
import { LiveProps } from "../live-props";
import { fromFolder, listFolder } from "../theme";

export default function VoodooButtonPreview() {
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
