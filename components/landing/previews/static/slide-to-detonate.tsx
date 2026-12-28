"use client";

import { SlideToDetonate } from "@/components/evil-buttons/slide-to-detonate";

export default function StaticSlideToDetonatePreview() {
  return (
    <SlideToDetonate
      label="Slide to detonate"
      threshold={0.9}
      resistance={0.35}
      smoothness={0.4}
      resetAfter={1600}
    />
  );
}
