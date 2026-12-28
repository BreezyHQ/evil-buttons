"use client";

import EvilEyeButton from "@/components/evil-buttons/evil-eye-button";
import { DeferredWebGLPreview } from "../shared";

export default function StaticEvilEyeButtonPreview() {
  return (
    <DeferredWebGLPreview label="I see you">
      <EvilEyeButton>I see you</EvilEyeButton>
    </DeferredWebGLPreview>
  );
}
