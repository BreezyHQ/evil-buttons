"use client";

import { MorphStatusButton } from "@/components/evil-buttons/morph-status-button";

export default function StaticMorphStatusButtonPreview() {
  return (
    <MorphStatusButton
      label="Save changes"
      loadingLabel="Working…"
      successLabel="Done"
      errorLabel="It broke. Your fault."
      resetAfter={1800}
      onClick={() => new Promise((resolve) => setTimeout(resolve, 1200))}
    />
  );
}
