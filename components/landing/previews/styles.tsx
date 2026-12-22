"use client";

import { useDialKit } from "dialkit";
import { NeonButton } from "@/components/evil-buttons/neon-button";
import { RansomButton } from "@/components/evil-buttons/ransom-button";
import { SlimeButton } from "@/components/evil-buttons/slime-button";
import { FlipDotButton } from "@/components/evil-buttons/flip-dot-button";
import { HoloButton } from "@/components/evil-buttons/holo-button";
import { RetroButton } from "@/components/evil-buttons/retro-button";
import { LiveProps } from "./live-props";

export function NeonButtonPreview() {
  const p = useDialKit(
    "NeonButton",
    { label: "HELLO", color: "#ff2d55" },
    { id: "neon-button" },
  );

  return (
    <LiveProps>
      <NeonButton label={p.label} color={p.color} />
    </LiveProps>
  );
}

export function RansomButtonPreview() {
  const p = useDialKit(
    "RansomButton",
    { label: "Pay up" },
    { id: "ransom-button" },
  );

  return (
    <LiveProps>
      <RansomButton label={p.label} />
    </LiveProps>
  );
}

export function SlimeButtonPreview() {
  const p = useDialKit(
    "SlimeButton",
    { label: "Touch it", color: "#7ed321" },
    { id: "slime-button" },
  );

  return (
    <LiveProps>
      <SlimeButton label={p.label} color={p.color} />
    </LiveProps>
  );
}

export function FlipDotButtonPreview() {
  const p = useDialKit(
    "FlipDotButton",
    { label: "Don't", pressedLabel: "\u2620boo\u2620", dotSize: [4, 3, 7, 1], holdFor: [1500, 300, 5000] },
    { id: "flip-dot-button" },
  );

  return (
    <LiveProps>
      <FlipDotButton label={p.label} pressedLabel={p.pressedLabel} dotSize={p.dotSize} holdFor={p.holdFor} />
    </LiveProps>
  );
}

export function HoloButtonPreview() {
  const p = useDialKit(
    "HoloButton",
    { label: "Authentic", tilt: [14, 0, 40, 1] },
    { id: "holo-button" },
  );

  return (
    <LiveProps>
      <HoloButton label={p.label} tilt={p.tilt} />
    </LiveProps>
  );
}

export function RetroButtonPreview() {
  const p = useDialKit(
    "RetroButton",
    {
      label: "Shut down...",
      hungLabel: "Not responding",
      crashLabel: "Fatal exception 0E",
      crashes: true,
    },
    { id: "retro-button" },
  );

  return (
    <LiveProps>
      <RetroButton label={p.label} hungLabel={p.hungLabel} crashLabel={p.crashLabel} crashes={p.crashes} />
    </LiveProps>
  );
}
