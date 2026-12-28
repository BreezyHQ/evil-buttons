"use client";

import { CopyButton } from "@/components/evil-buttons/copy-button";

export default function StaticCopyButtonPreview() {
  return (
    <CopyButton
      value="npx evil-buttons@latest init"
      copyLabel="Copy"
      copiedLabel="Copied"
      timeout={1500}
    />
  );
}
