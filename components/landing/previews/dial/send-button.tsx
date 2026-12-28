"use client";

import { useDialKit } from "dialkit";
import { SendButton } from "@/components/evil-buttons/send-button";
import { LiveProps } from "../live-props";

export default function SendButtonPreview() {
  const p = useDialKit(
    "SendButton",
    { label: "Send", ghostedLabel: "Left on read", leaveOnRead: true, resetAfter: [2000, 500, 8000] },
    { id: "send-button" },
  );

  return (
    <LiveProps>
      <SendButton
        label={p.label}
        ghostedLabel={p.ghostedLabel}
        leaveOnRead={p.leaveOnRead}
        resetAfter={p.resetAfter}
      />
    </LiveProps>
  );
}
