"use client";

import { useDialKit } from "dialkit";
import { HeartButton } from "@/components/evil-buttons/heart-button";
import { LiveProps } from "../live-props";

export default function HeartButtonPreview() {
  const p = useDialKit("HeartButton", { count: [999, 0, 99999, 1] }, { id: "heart-button" });

  return (
    <LiveProps>
      <HeartButton count={Math.round(p.count)} />
    </LiveProps>
  );
}
