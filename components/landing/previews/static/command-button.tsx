"use client";

import { CommandButton } from "@/components/evil-buttons/command-button";

export default function StaticCommandButtonPreview() {
  return (
    <CommandButton shortcut="mod+s" showShortcut preventDefault>
      Save
    </CommandButton>
  );
}
