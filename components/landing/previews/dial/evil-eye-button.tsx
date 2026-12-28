"use client";

import EvilEyeButton from "@/components/evil-buttons/evil-eye-button";
import { DeferredWebGLPreview } from "../shared";
import { useThemedDialKit } from "../use-themed-dial-kit";
import { LiveProps } from "../live-props";

export default function EvilEyeButtonPreview() {
  const p = useThemedDialKit(
    "EvilEyeButton",
    () => ({
      label: "I see you",
      blink: true,
      eye: {
        eyeColor: "#ff6f37",
        intensity: [1.3, 0, 3, 0.01],
        pupilSize: [0.62, 0, 1, 0.01],
        irisWidth: [0.22, 0, 1, 0.01],
        glowIntensity: [0.5, 0, 1, 0.01],
        scale: [1.7, 0.6, 3, 0.01],
        noiseScale: [0.8, 0, 2, 0.01],
        pupilFollow: [0.8, 0, 1, 0.01],
        flameSpeed: [0.8, 0, 2, 0.01],
      },
    }),
    { id: "evil-eye-button-v3" },
  );

  return (
    <DeferredWebGLPreview label={p.label}>
      <LiveProps>
        <EvilEyeButton
          blink={p.blink}
          eyeColor={p.eye.eyeColor}
          intensity={p.eye.intensity}
          pupilSize={p.eye.pupilSize}
          irisWidth={p.eye.irisWidth}
          glowIntensity={p.eye.glowIntensity}
          scale={p.eye.scale}
          noiseScale={p.eye.noiseScale}
          pupilFollow={p.eye.pupilFollow}
          flameSpeed={p.eye.flameSpeed}
        >
          {p.label}
        </EvilEyeButton>
      </LiveProps>
    </DeferredWebGLPreview>
  );
}
