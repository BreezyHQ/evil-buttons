"use client";

import ChromeButton from "@/components/evil-buttons/chrome-button";
import { DeferredWebGLPreview } from "../shared";

export default function StaticChromeButtonPreview() {
  return (
    <DeferredWebGLPreview label="Continue">
      <ChromeButton>Continue</ChromeButton>
    </DeferredWebGLPreview>
  );
}
