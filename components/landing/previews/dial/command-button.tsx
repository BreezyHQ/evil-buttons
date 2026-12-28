"use client";

import { useDialKit } from "dialkit";
import { CommandButton } from "@/components/evil-buttons/command-button";
import { LiveProps } from "../live-props";

export default function CommandButtonPreview() {
  const p = useDialKit(
    "CommandButton",
    {
      label: "Save",
      shortcut: "mod+s",
      showShortcut: true,
      preventDefault: true,
    },
    { id: "command-button" },
  );

  return (
    <LiveProps>
      <CommandButton
        shortcut={p.shortcut}
        showShortcut={p.showShortcut}
        preventDefault={p.preventDefault}
      >
        {p.label}
      </CommandButton>
    </LiveProps>
  );
}
