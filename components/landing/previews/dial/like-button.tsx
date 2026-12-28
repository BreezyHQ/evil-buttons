"use client";

import { useDialKit } from "dialkit";
import { LikeButton } from "@/components/evil-buttons/like-button";
import { LiveProps } from "../live-props";

export default function LikeButtonPreview() {
  const p = useDialKit("LikeButton", { count: [4269, 0, 99999, 1] }, { id: "like-button" });

  return (
    <LiveProps>
      <LikeButton count={Math.round(p.count)} />
    </LiveProps>
  );
}
