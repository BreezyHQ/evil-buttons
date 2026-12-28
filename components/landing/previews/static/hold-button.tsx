"use client";

import { HoldButton } from "@/components/evil-buttons/hold-button";

export default function StaticHoldButtonPreview() {
  return (
    <HoldButton
      label="Hold to delete"
      holdingLabel="Keep holding…"
      successLabel="Deleted"
      duration={1500}
      resetAfter={1400}
    />
  );
}
