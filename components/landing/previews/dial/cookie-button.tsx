"use client";

import { useDialKit } from "dialkit";
import { CookieButton } from "@/components/evil-buttons/cookie-button";
import { LiveProps } from "../live-props";

export default function CookieButtonPreview() {
  const p = useDialKit(
    "CookieButton",
    { label: "Accept cookies", acceptedLabel: "We see you now", resetAfter: [3000, 500, 8000] },
    { id: "cookie-button" },
  );

  return (
    <LiveProps>
      <CookieButton label={p.label} acceptedLabel={p.acceptedLabel} resetAfter={p.resetAfter} />
    </LiveProps>
  );
}
