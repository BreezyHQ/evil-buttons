"use client";

import { useDialKit } from "dialkit";
import { UpvoteButton } from "@/components/evil-buttons/upvote-button";
import { LiveProps } from "../live-props";

export default function UpvoteButtonPreview() {
  const p = useDialKit("UpvoteButton", { score: [665, -999, 99999, 1] }, { id: "upvote-button" });

  return (
    <LiveProps>
      <UpvoteButton score={Math.round(p.score)} />
    </LiveProps>
  );
}
