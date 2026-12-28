"use client";

import { useDialKit } from "dialkit";
import { SkipAdButton } from "@/components/evil-buttons/skip-ad-button";
import { LiveProps } from "../live-props";

export default function SkipAdButtonPreview() {
  const p = useDialKit(
    "SkipAdButton",
    { seconds: [5, 1, 15, 1], ads: [2, 1, 6, 1], moreLabel: "One more ad", resetAfter: [2000, 500, 8000] },
    { id: "skip-ad-button" },
  );

  return (
    <LiveProps>
      <SkipAdButton
        key={`${p.seconds} ${p.ads}`}
        seconds={Math.round(p.seconds)}
        ads={Math.round(p.ads)}
        moreLabel={p.moreLabel}
        resetAfter={p.resetAfter}
      />
    </LiveProps>
  );
}
