"use client";

import { useDialKit } from "dialkit";
import { fromFolder, listFolder } from "../theme";
import { DoubtButton } from "@/components/evil-buttons/doubt-button";
import { LiveProps } from "../live-props";

export default function DoubtButtonPreview() {
  const p = useDialKit(
    "DoubtButton",
    {
      label: "Delete everything",
      successLabel: "Too late.",
      resetAfter: [1600, 0, 5000],
      confirmations: listFolder([
        "Are you sure?",
        "Really, truly sure?",
        "There is no undo. Still?",
        "Think of the consequences.",
        "I am obligated to ask again.",
        "Last chance. Absolutely certain?",
      ]),
    },
    { id: "doubt-button" },
  );

  return (
    <LiveProps>
      <DoubtButton
        label={p.label}
        successLabel={p.successLabel}
        resetAfter={p.resetAfter}
        confirmations={fromFolder(p.confirmations)}
      />
    </LiveProps>
  );
}
