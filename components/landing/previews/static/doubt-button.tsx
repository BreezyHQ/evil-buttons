"use client";

import { DoubtButton } from "@/components/evil-buttons/doubt-button";

export default function StaticDoubtButtonPreview() {
  return (
    <DoubtButton
      label="Delete everything"
      successLabel="Too late."
      resetAfter={1600}
    />
  );
}
