"use client";

import { useDialKit } from "dialkit";
import { CopyButton } from "@/components/evil-buttons/copy-button";
import { LiveProps } from "../live-props";

export default function CopyButtonPreview() {
  const p = useDialKit(
    "CopyButton",
    {
      value: "npx evil-buttons@latest init",
      copyLabel: "Copy",
      copiedLabel: "Copied",
      errorLabel: "Failed",
      timeout: [1500, 500, 5000],
      showValue: true,
    },
    { id: "copy-button" },
  );

  return (
    <LiveProps>
      <CopyButton
        value={p.value}
        copyLabel={p.copyLabel}
        copiedLabel={p.copiedLabel}
        errorLabel={p.errorLabel}
        timeout={p.timeout}
        showValue={p.showValue}
      />
    </LiveProps>
  );
}
